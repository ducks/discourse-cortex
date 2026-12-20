"""Collect a bounded sample from the anonymous, public Meta forum."""
import json, time, urllib.request, urllib.error, sys, pathlib, re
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
    def handle_starttag(self,tag,attrs):
        attrs=dict(attrs)
        if tag=="a":
            url=urlsplit(urljoin(base,attrs.get("href") or ""))
            match=re.fullmatch(r"/t/(?:(?!\d+/)[^/]+/)?(\d+)(?:/\d+)?/?",url.path)
            if match and url.netloc=="meta.discourse.org": found.add(int(match[1]))
        if tag=="aside" and (attrs.get("data-topic") or "").isdigit():
            found.add(int(attrs["data-topic"]))

if __name__=="__main__":
    output=pathlib.Path(sys.argv[1])
    pending=[int(s) for s in sys.argv[2:]] or [t["id"] for t in get("latest.json")["topic_list"]["topics"] if not t["pinned"]][:12]
    seen=set()
    sample=[]
    while pending and len(seen)<36:
        tid=pending.pop(0)
        if tid in seen: continue
        seen.add(tid)
        try: t=get(f"t/{tid}.json")
        except urllib.error.HTTPError as e:
            if e.code in (403,404,410):continue
            raise
        if t["id"]!=tid or t.get("archetype")!="regular" or not t.get("visible",True):continue
        found=set()
        posts=[]
        for p in t["post_stream"]["posts"]:
            if p["post_type"]!=1 or p.get("hidden") or p.get("deleted_at") or p.get("topic_id")!=tid:continue
            Links().feed(p["cooked"])
            posts.append(dict(number=p["post_number"],user=p.get("user_id") or 0,cooked=p["cooked"],likes=next((a["count"] for a in p.get("actions_summary",[]) if a["id"]==2),0),solved=bool(p.get("accepted_answer"))))
        if not posts or posts[0]["number"]!=1: continue
        sample.append(dict(id=tid,title=t["title"],category=t["category_id"],tags=[v if isinstance(v,str) else v["name"] for v in t.get("tags",[])],posts=posts))
        pending.extend(sorted(found-seen)[:5])
        print(tid,len(posts),len(found),flush=True)
        output.write_text(json.dumps(sample))
