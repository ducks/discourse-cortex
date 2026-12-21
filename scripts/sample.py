"""Collect a bounded sample from the anonymous, public Meta forum."""
import argparse, json, time, urllib.request, urllib.error, pathlib, re
from urllib.parse import urljoin, urlsplit
from html.parser import HTMLParser

base="https://meta.discourse.org/"
class LocalOnly(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,req,fp,code,msg,headers,url):
        if urlsplit(url).netloc!=urlsplit(base).netloc or not url.startswith(base):
            raise ValueError("Off-site redirect")
        return super().redirect_request(req,fp,code,msg,headers,url)
opener=urllib.request.build_opener(LocalOnly)
def get(route):
    time.sleep(1.1)
    req=urllib.request.Request(base+route,headers={"Accept":"application/json","User-Agent":"DiscourseCortex/0.1 (public graph demo)"})
    with opener.open(req,timeout=18) as r:
        data=r.read(4*1024*1024+1)
        if len(data)>4*1024*1024: raise ValueError("response too large")
        return json.loads(data)

class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.found=set()

    def handle_starttag(self,tag,attrs):
        attrs=dict(attrs)
        if tag=="a":
            url=urlsplit(urljoin(base,attrs.get("href") or ""))
            match=re.fullmatch(r"/t/(?:(?!\d+/)[^/]+/)?(\d+)(?:/\d+)?/?",url.path)
            if match and url.netloc=="meta.discourse.org": self.found.add(int(match[1]))
        if tag=="aside" and (attrs.get("data-topic") or "").isdigit():
            self.found.add(int(attrs["data-topic"]))

def references(posts):
    parser=Links()
    for post in posts:
        parser.feed(post["cooked"])
        parser.reset()
    return parser.found

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output",type=pathlib.Path)
    parser.add_argument("ids",nargs="*",type=int)
    parser.add_argument("--limit",type=int,default=36)
    parser.add_argument("--pages",type=int,default=1)
    parser.add_argument("--resume",action="store_true")
    args=parser.parse_args()
    if not 1<=args.limit<=250 or not 1<=args.pages<=5:
        parser.error("Use 1-250 topics and 1-5 feed pages")
    output=args.output
    if output.exists() and not args.resume:
        parser.error("Output exists. Choose a new path or use --resume")
    sample=json.loads(output.read_text()) if output.exists() else []
    seen={t["id"] for t in sample}
    pending=list(args.ids)
    if not pending and len(sample)<args.limit:
        for page in range(args.pages):
            route="latest.json" if not page else f"latest.json?page={page}"
            feed=get(route)["topic_list"]["topics"]
            pending.extend([t["id"] for t in feed if not t["pinned"]][:12 if args.pages==1 else 30])
    for t in sample:
        pending.extend(sorted(references(t["posts"])-seen)[:5])
    attempts=0
    while pending and len(sample)<args.limit and attempts<args.limit:
        tid=pending.pop(0)
        if tid in seen: continue
        attempts+=1
        seen.add(tid)
        try: t=get(f"t/{tid}.json")
        except urllib.error.HTTPError as e:
            if e.code in (403,404,410):continue
            raise
        if t["id"]!=tid or t.get("archetype")!="regular" or not t.get("visible",True):continue
        posts=[]
        for p in t["post_stream"]["posts"]:
            if p["post_type"]!=1 or p.get("hidden") or p.get("deleted_at") or p.get("topic_id")!=tid:continue
            posts.append(dict(number=p["post_number"],user=p.get("user_id") or 0,cooked=p["cooked"],likes=next((a["count"] for a in p.get("actions_summary",[]) if a["id"]==2),0),solved=bool(p.get("accepted_answer"))))
        if not posts or posts[0]["number"]!=1: continue
        sample.append(dict(id=tid,title=t["title"],category=t["category_id"],tags=[v if isinstance(v,str) else v["name"] for v in t.get("tags",[])],posts=posts))
        found=references(posts)
        pending.extend(sorted(found-seen)[:5])
        print(len(sample),tid,len(posts),len(found),flush=True)
        tmp=output.with_suffix(output.suffix+".tmp")
        tmp.write_text(json.dumps(sample))
        tmp.replace(output)
