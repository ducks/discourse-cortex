import os, json, subprocess, sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
site=json.loads((root/"evidence-private/site.json").read_text())
base="http://127.0.0.1:4591/"
def env(role="writer",url=base,category="corpus",write=False):
    viewer=site[role]
    return dict(CORTEX_BASE_URL=url,CORTEX_CATEGORY_ID=str(site[category]),
                CORTEX_API_USERNAME=viewer["username"],CORTEX_API_KEY=viewer["key"],
                CORTEX_EDITOR_IDS=",".join(str(site[k]["id"]) for k in ["writer","editor","queued"]),
                CORTEX_WRITE=str(int(write)),CORTEX_TRACE="1")
def call(*args,config=None,error=None):
    proc=subprocess.run([root/"target/debug/cortex",*map(str,args)],env=config or env(),capture_output=True,text=True)
    lines=proc.stderr.splitlines()
    if proc.returncode:
        assert error and lines[-1].startswith(error), (proc.returncode,lines[-5:])
        lines.pop()
    else:
        assert not error, error
    assert all(line.split()[1].startswith(("/api/","/forum/api/")) for line in lines), lines
    return json.loads(proc.stdout) if not error else None
def doctor():
    for url in [base,"http://127.0.0.1:4592/forum/"]:
        for role in ["writer","editor","outsider"]:
            cfg=env(role,url)
            result=call("doctor",site["sentinel"],config=cfg,error="access_denied" if role=="outsider" else None)
            if result:
                assert result["viewer"]==site[role]["id"]
                print(result)
        for override in [dict(CORTEX_API_USERNAME="wrong"),dict(CORTEX_API_KEY="bogus")]:
            call("doctor",site["sentinel"],config=env(url=url)|override,error="access_denied")
        print("Outsider and wrong credentials denied")
def reader():
    cfg=env(category="pages")
    call("list",config=cfg,error="incomplete")
    ids=call("list","--limit",60,config=cfg)
    assert ids==sorted(site["ids"]) and len(ids)==51
    posts=call("inspect",site["long"],config=cfg)["posts"]
    assert [p["postNumber"] for p in posts]==[i for i in range(1,24) if i!=10]
    assert posts[0]["paragraphs"][:2]==["Page 1 contains test data.","Another paragraph."]
    print(len(ids),len(posts),posts[-1]["paragraphs"])
import uuid
def memory(title=None,text="The **literal** @cxeditor <marker> & item.",op=None):
    return ["remember","--title",title or "Reference decision "+uuid.uuid4().hex[:10],"--text",text,"--source","Test review","--op",op or str(uuid.uuid4())]
def remember():
    cfg=env(write=True)
    args=memory()
    first=call(*args,config=cfg)
    assert first["status"]=="published"
    assert call(*args,config=cfg)==first
    args[4]="Different decision"
    call(*args,config=cfg,error="conflict")
    call(*memory("X"),config=cfg,error="validation_failed")
    queued=call(*memory(),config=env(role="queued",write=True))
    assert queued["status"]=="pending" and "url" not in queued
    print("Published, replayed, rejected changed op and short title, queued")
    lost_response(cfg)
def lost_response(cfg):
    import http.client, http.server, threading
    requests=[]
    class Drop(http.server.BaseHTTPRequestHandler):
        def log_message(self,*args):
            pass
        def do_GET(self):
            client=http.client.HTTPConnection("127.0.0.1",4591,timeout=20)
            client.request(self.command,self.path,self.rfile.read(int(self.headers.get("Content-Length",0))),dict(self.headers))
            response=client.getresponse()
            raw=response.read()
            if self.command=="POST":
                requests.append(response.status)
                self.close_connection=True
                return
            self.send_response(response.status)
            self.end_headers()
            self.wfile.write(raw)
        do_POST=do_GET
    args=memory(text="Resilient response test "+str(uuid.uuid4()))
    with http.server.HTTPServer(("127.0.0.1",0),Drop) as proxy:
        threading.Thread(target=proxy.serve_forever,daemon=True).start()
        try:
            call(*args,config=cfg|{"CORTEX_BASE_URL":f"http://127.0.0.1:{proxy.server_port}/"},error="outcome_unknown")
        finally:
            proxy.shutdown()
    assert requests==[201],requests
    assert call(*args,config=cfg)["op"]==args[-1]
    print("Dropped 201 after one real POST, recovered receipt")
def corrections():
    token=uuid.uuid4().hex[:10]
    cfg=env(write=True)
    tid=call(*memory("In place edit "+token,"Before review "+token),config=cfg)["topicId"]
    before=call("resolve",tid)
    subprocess.run(["bash","scripts/fixture.sh","edit"],check=True)
    after=call("resolve",tid)
    assert before["postId"]==after["postId"] and after["text"]=="After review "+token
    long=call("resolve",site["long"],config=env(category="pages"))
    assert long["postNumber"]==23 and long["text"]=="Last visible replacement."
    args=["correct","--topic",tid,"--base",1,"--text","Final review "+token,"--op",str(uuid.uuid4())]
    wrote=call(*args,config=cfg)
    assert call(*args,config=cfg)==wrote
    args[-1]=str(uuid.uuid4())
    call(*args,config=cfg,error="conflict")
    assert call("resolve",tid)["postId"]==wrote["postId"]
    print("Edited opener, post 23, correction replay, stale base passed")
def fixture(action):
    subprocess.run(["bash","scripts/fixture.sh",action],check=True)
def recall():
    token=uuid.uuid4().hex[:10]
    cfg=env(write=True)
    tid=call(*memory("Stable location "+token,"Dublin"+token),config=cfg)["topicId"]
    r=call("correct","--topic",tid,"--base",1,"--text","Oslo "+token+" 界"*150,"--op",uuid.uuid4(),config=cfg)
    def read(q):
        return call("recall",q,"--json")["hits"]
    hit=read(token)[0]
    assert hit["url"]==r["url"] and hit["postId"]==r["postId"] and hit["excerpt"].startswith("Oslo") and len(hit["excerpt"].encode())<=500
    assert not read("Dublin"+token) and not read("unrelated"+token)
    for verb in ("Delete","Move"):
        call(*memory(verb+" fixture "+token,"obsolete"+token+" "+verb),config=cfg)
    assert len(read("obsolete"+token))==2
    fixture("remove")
    assert not read("obsolete"+token)
    try:
        fixture("revoke")
        assert not read(token)
    finally:
        fixture("restore")
    assert read(token)[0]["postId"]==r["postId"]
    print("Fresh citation, UTF-8, old text, unrelated, deletion, move, revoke and restore passed")
def mcp():
    subprocess.run(["cargo","test","--locked","--test","mcp","--","--ignored"],check=True,env=dict(os.environ)|env())
def learning():
    fixture("cross")
    site.update(json.loads((root/"evidence-private/site.json").read_text()))
    cfg=env(category="cross_source",write=True)|{"CORTEX_RELATED_CATEGORY_IDS":str(site["cross_target"])}
    editor=env("editor",category="cross_source",write=True)|{"CORTEX_RELATED_CATEGORY_IDS":str(site["cross_target"])}
    suffix=str(site["cross_source"])
    a=call(*memory("Zephyr flight plan "+suffix,"Launch checklist for flight "+suffix),config=cfg)["topicId"]
    b=call(*memory("Helsinki cluster "+suffix,"Cluster location in Finland "+suffix),
           config=env(category="cross_target",write=True))["topicId"]
    def hits(c=cfg):
        return call("recall","Zephyr","--mode","hybrid","--explain",config=c)["hits"]
    assert len(hits())==len(hits())==1
    args=["useful",a,b,"--op",uuid.uuid4()]
    call(*args,config=editor,error="access_denied")
    receipt=call(*args,config=cfg)
    assert call(*args,config=cfg)==receipt
    result=hits()
    assert [h["topicId"] for h in result]==[a,b]
    assert result[1]["components"]["learned"][0]["posts"]==[receipt["postId"]]
    assert not call("graph",config=cfg)["edges"]
    repeat=call("useful",a,b,"--op",uuid.uuid4(),config=cfg)
    latest=hits()[1]
    assert latest["components"]["learned"][0]["posts"]==[repeat["postId"]]
    assert latest["score"]==result[1]["score"]
    assert len(hits(editor))==1
    call("correct","--topic",a,"--base",1,"--text","Changed launch plan","--op",uuid.uuid4(),config=cfg)
    assert len(hits())==1
    print("Verified co-use, replay, access filtering, correction and separation from citations")

def cross():
    fixture("cross")
    site.update(json.loads((root/"evidence-private/site.json").read_text()))
    primary=env(category="cross_source",write=True)
    related={"CORTEX_RELATED_CATEGORY_IDS":str(site["cross_target"])}
    writer=primary|related
    editor=env("editor",category="cross_source",write=True)|related
    suffix=str(site["cross_source"])
    a=call(*memory("Zephyr launch "+suffix,"Release review "+suffix),config=writer)["topicId"]
    b=call(*memory("Hosting location "+suffix,"Helsinki cluster "+suffix),
           config=env(category="cross_target",write=True))["topicId"]
    def link(src,dst):
        return ["associate","--topic",src,"--target",dst,"--relation","cites","--op",uuid.uuid4()]
    def hits(cfg):
        return call("recall","Zephyr","--mode","graph","--explain",config=cfg)["hits"]
    assert [h["topicId"] for h in hits(writer)]==[a]
    args=link(a,b)
    call(*args,config=primary,error="access_denied")
    call(*link(b,a),config=writer,error="access_denied")
    call("correct","--topic",b,"--base",1,"--text","Forbidden correction","--op",uuid.uuid4(),
         config=writer,error="access_denied")
    receipt=call(*args,config=writer)
    assert call(*args,config=writer)==receipt
    graph=call("graph",config=writer)
    assert {n["topicId"]:n["categoryId"] for n in graph["nodes"]}=={a:site["cross_source"],b:site["cross_target"]}
    assert [(e["source"],e["target"]) for e in graph["edges"]]==[(a,b)]
    result=hits(writer)
    assert [h["topicId"] for h in result]==[a,b]
    assert result[1]["components"]["lexical"]==0 and "Helsinki" in result[1]["excerpt"]
    assert call("recall","Helsinki",config=writer)["hits"][0]["categoryId"]==site["cross_target"]
    assert "categoryId" not in hits(primary)[0]
    for cfg in [primary,editor]:
        visible=call("graph",config=cfg)
        assert not visible["edges"] and [n["topicId"] for n in visible["nodes"]]==[a]
        assert [h["topicId"] for h in hits(cfg)]==[a]
        assert not call("recall","Helsinki",config=cfg)["hits"]
    call(*link(a,b),config=editor,error="access_denied")
    call("reinforce","--topic",b,"--edge",2,"--delta",1,"--op",uuid.uuid4(),
         config=writer,error="access_denied")
    print("Verified cross-category activation, provenance, replay, primary writes and restricted visibility")

def links():
    fixture("links")
    site.update(json.loads((root/"evidence-private/site.json").read_text()))
    cfg=env(category="links",write=True)
    def run(*args,error=None):
        return call(*args,config=cfg,error=error)
    def add(label,text):
        return run(*memory(f"Graph {label} {site['links']}",text+" "+str(site["links"])))["topicId"]
    a=add("source","The Zephyr project needs a deployment review.")
    b=add("middle","Deployment uses a dedicated cluster.")
    c=add("target","The cluster lives in Helsinki.")
    def link(src,dst,kind,op=None,error=None):
        return run("associate","--topic",src,"--target",dst,"--relation",kind,"--op",op or uuid.uuid4(),error=error)
    first=link(a,b,"depends_on")
    assert link(a,b,"depends_on",first["op"])==first
    assert link(a,b,"depends_on")["postId"]==first["postId"]
    link(a,c,"related",first["op"],"conflict")
    link(a,a,"related",error="invalid_input")
    link(a,site["long"],"related",error="access_denied")
    args={"topic":b,"target":c,"relation":"cites","op":str(uuid.uuid4())}
    request={"jsonrpc":"2.0","method":"tools/call","params":{"name":"associate","arguments":args},"id":1}
    def invoke(write):
        output=subprocess.check_output([root/"target/debug/cortex-mcp"],env=env(category="links",write=write),input=json.dumps(request)+"\n",text=True)
        return json.loads(output)["result"]
    assert invoke(False)["isError"]
    assert json.loads(invoke(True)["content"][0]["text"])["postNumber"]==2
    link(c,a,"related")
    assert run("resolve",a)["postNumber"]==1
    assert len(run("inspect",a)["posts"])==2
    graph=run("graph")
    assert graph==run("graph")
    assert [n["topicId"] for n in graph["nodes"]]==[a,b,c]
    assert [(e["source"],e["target"]) for e in graph["edges"]]==[(a,b),(b,c),(c,a)]
    assert graph["edges"][0]["postId"]==first["postId"]
    try:
        fixture("hide-link")
        hidden=run("graph")
        assert hidden["nodes"]==graph["nodes"][::2] and hidden["edges"]==graph["edges"][2:]
    finally:
        fixture("show-link")
    assert run("graph")==graph
    print("Restored",graph)
def index():
    import urllib.request
    fixture("discovery")
    site.update(json.loads((root/"evidence-private/site.json").read_text()))
    cfg=env(category="native")|dict(CORTEX_DISCOVER="1")
    server=subprocess.Popen([root/"target/debug/cortex-viewer"],env=cfg,stdout=subprocess.PIPE,text=True)
    try:
        origin,token=server.stdout.readline().strip().split("/#")
        def search():
            request=urllib.request.Request(origin+"/search",data=b"Zephyr",headers={"Origin":origin,"X-Cortex":token})
            with urllib.request.urlopen(request,timeout=40) as r:
                data=json.load(r)
            assert data["graph"]==call("graph",config=cfg)
            assert data["result"]==call("recall","Zephyr","--mode","graph","--explain","--limit",10,config=cfg)
            return data["result"]["hits"]
        first=search()
        assert len(first)==3 and "Helsinki" in first[-1]["excerpt"] and search()==first
        fixture("native-edit")
        assert "Oslo" in search()[-1]["excerpt"]
        fixture("native-delete")
        assert len(search())==2
        try:
            fixture("revoke")
            assert search()==[]
        finally:
            fixture("restore")
        assert len(search())==2
        print("Warm viewer matched fresh graph and recall after edit, delete, revoke and restore")
    finally:
        server.terminate()
        server.wait(timeout=10)
def discovery():
    fixture("discovery")
    site.update(json.loads((root/"evidence-private/site.json").read_text()))
    a,b,c=site["native_ids"]
    cfg=env(category="native")
    assert not call("graph",config=cfg)["nodes"]
    cfg.pop("CORTEX_EDITOR_IDS")
    cfg["CORTEX_DISCOVER"]="1"
    graph=call("graph",config=cfg)
    assert graph["source"]=="inferred"
    assert {(e["source"],e["target"],e["postNumber"]) for e in graph["edges"]}=={(a,b,1),(b,c,1)},graph
    assert len(call("recall","Zephyr",config=cfg)["hits"])==1
    hits=call("recall","Zephyr","--mode","graph","--explain",config=cfg)["hits"]
    assert [h["topicId"] for h in hits]==[a,b,c]
    assert "Helsinki" in hits[-1]["excerpt"] and hits[-1]["components"]["lexical"]==0
    req={"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"recall","arguments":{"query":"Zephyr","mode":"graph","explain":True}}}
    result=subprocess.check_output([root/"target/debug/cortex-mcp"],input=json.dumps(req)+"\n",text=True,env=cfg)
    assert json.loads(json.loads(result)["result"]["content"][0]["text"])["hits"]==hits
    outside=env("outsider",category="native")|dict(CORTEX_DISCOVER="1")
    assert not call("graph",config=outside)["nodes"]
    call("graph",config=cfg|dict(CORTEX_WRITE="1"),error="invalid_configuration")
    print("Ordinary posts, two hops, outsider isolation and write refusal passed")
def activation():
    cfg=env(category="links")
    def ask(*args):
        return call("recall","Zephyr",*args,config=cfg)["hits"]
    direct=ask()
    assert len(direct)==1
    opts=["--mode","graph","--explain"]
    hits=ask(*opts)
    assert len(hits)==3 and "Helsinki" in hits[2]["excerpt"]
    for hit,expected in zip(hits,[1,.4,.16]):
        assert abs(hit["score"]-expected)<1e-6
    middle=hits[1]["topicId"]
    assert str(middle) in hits[2]["components"]["activation"]["incoming"][1]
    req={"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"recall","arguments":{"query":"Zephyr","mode":"graph","explain":True}}}
    result=subprocess.check_output([root/"target/debug/cortex-mcp"],input=json.dumps(req)+"\n",text=True,env=cfg)
    assert json.loads(json.loads(result)["result"]["content"][0]["text"])["hits"]==hits
    try:
        fixture("hide-link")
        remaining=ask(*opts)
        assert remaining==hits[:1]
    finally:
        fixture("show-link")
    assert ask(*opts)==hits
    print(json.dumps(hits,indent=2))
def feedback():
    links()
    cfg=env(category="links",write=True)
    a,b,c=[n["topicId"] for n in call("graph",config=cfg)["nodes"]]
    call("associate","--topic",a,"--target",c,"--relation","related","--op",uuid.uuid4(),config=cfg)
    def split(w):
        hits=call("recall","Zephyr","--mode","graph","--explain",config=cfg)["hits"]
        parts={h["topicId"]:h["components"]["activation"]["hops"][0] for h in hits}
        assert abs(parts[b]-.4*w/(1+w))<1e-6 and abs(parts[c]-.4/(1+w))<1e-6
        print("weight",w,parts)
    def vote(delta,role="editor",error=None):
        return call("reinforce","--topic",a,"--edge",2,"--delta",delta,"--op",uuid.uuid4(),config=env(role=role,category="links",write=True),error=error)
    vote(1,"writer","access_denied")
    vote(2,error="invalid_input")
    split(1)
    vote(1)
    split(1.25)
    vote(-1)
    split(.75)
    fixture("drop-feedback")
    split(1.25)
def review_memory():
    import tempfile
    assert os.environ["CORTEX_DISPOSABLE_ORIGIN"] == base.rstrip("/")
    fixture("review")
    site.update(json.loads((root/"evidence-private/site.json").read_text()))
    cfg=env(category="review",write=True)
    reader=env(category="review") | {"PATH":os.environ["PATH"]}
    with tempfile.TemporaryDirectory() as folder:
        project=Path(folder)/"sample"
        project.mkdir()
        os.chdir(project)
        def git(*args):
            subprocess.run(["git", "-c", "user.name=Cortex Fixture",
                            "-c", "user.email=fixture@example.invalid", *args],
                           check=True, capture_output=True)
        peers={"alpha":"durable event delivery cursor", "beta":"recover missed edits offline"}
        for name,terms in [*peers.items(),("sample"," ".join(peers.values()))]:
            directory=Path(folder)/name
            directory.mkdir(exist_ok=True)
            os.chdir(directory)
            git("init","-b","main")
            if name=="sample":
                for path in ["one.rs","two.rs"]:
                    Path(path).write_text("before")
            else:
                Path("tests").mkdir()
                Path("tests/recovery.rs").write_text("test "+name)
            git("add","-A")
            git("commit","-m","fixture")
            head=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
            Path(".arf/specs").mkdir(parents=True)
            Path(".arf/specs/test.arf").write_text(
                f"what='{terms}'\nwhy='Review'\n[context]\ncommit='{head}'\n")
            git("add","-A")
            git("commit","-m","spec")
        for name in ["one.rs","two.rs"]:
            Path(name).write_text("sensitive patch")
        query=["review","--diff","--preview","--repo","../alpha","--repo","../beta","--path"]
        report=call(*query,"one.rs",config={"PATH":os.environ["PATH"]})
        Path("report.json").write_text(json.dumps(report))
        for verdict in ["rejected","accepted"]:
            args=["review-decision","--report","report.json","--path","one.rs",
                  "--verdict",verdict,"--op",str(uuid.uuid4()),"--finding","Verify reconnect",
                  "--reason","Private rationale "+verdict]
            draft=call(*args,config=reader)
            assert draft["status"]=="draft" and "sensitive patch" not in json.dumps(draft)
            call(*args,"--publish",config=reader,error="access_denied")
            receipt=call(*args,"--publish",config=cfg)
            assert receipt["status"]=="published"
            assert call(*args,"--publish",config=cfg)==receipt
            call(*args[:-1],"different reason","--publish",config=cfg,error="conflict")
        current=call(*query,"one.rs","--memory",config=reader)
        assert [v["source"]["verdict"] for v in current["decisions"]]==["rejected","accepted"]
        assert current["decisions"][-1]["url"]==receipt["url"]
        assert "Private rationale" not in current["prompt"]
        assert not call(*query,"two.rs","--memory",config=reader)["decisions"]
        assert not call(*query,"one.rs","--memory",config=reader|{"CORTEX_EDITOR_IDS":str(site["editor"]["id"])})["decisions"]
        corrected=call("correct","--topic",receipt["topicId"],"--base",1,
                       "--text","Updated review rationale","--op",str(uuid.uuid4()),config=cfg)
        change=call(*query,"one.rs","--memory",config=reader)["decisions"][-1]
        assert change["url"]==corrected["url"] and change["text"]=="Updated review rationale"
        def ranked(path="one.rs",config=reader):
            return call(*query,path,"--memory",config=config)
        assert current["related"]==report["related"]
        assert [f["project"] for f in report["tests"]]==["alpha","beta"]
        pair=report["related"][1]
        def vote(verdict):
            args=["review-decision","--report","report.json","--path","one.rs",
                  "--verdict",verdict,"--op",str(uuid.uuid4()),"--finding","Verify reconnect",
                  "--reason","Private ranking decision","--from",pair["from"],"--related",pair["key"]]
            call(*args[:-1],"other/spec:test",config=reader,error="validation_failed")
            return call(*args,"--publish",config=cfg)["topicId"]
        accepted=vote("accepted")
        boosted=ranked()
        top=boosted["related"][0]
        assert top["key"]==pair["key"] and top["feedback"]=={"accepted":[accepted],"rejected":[],"weight":1.25}
        assert top["score"]==top["baseScore"]*1.25
        assert [f["project"] for f in boosted["tests"]]==["beta","alpha"]
        assert boosted["prompt"].index("test beta") < boosted["prompt"].index("test alpha")
        assert "Private ranking decision" not in boosted["prompt"]
        assert ranked("two.rs")["related"]==report["related"]
        assert ranked(config=reader|{"CORTEX_EDITOR_IDS":str(site["editor"]["id"])})["related"]==report["related"]
        rejected=vote("rejected")
        lowered=ranked()
        assert lowered["related"][1]["feedback"]=={"accepted":[],"rejected":[rejected],"weight":0.75}
        assert lowered["tests"]==report["tests"]
        assert call(*query,"one.rs",config={"PATH":os.environ["PATH"]})["related"]==report["related"]
        print("Verified scoped ranking, replacement and ordered peer tests")
        os.chdir(root)
        other=project.rename(Path(folder)/"other")
        os.chdir(other)
        assert not call(*query,"one.rs","--memory",config=reader)["decisions"]
        os.chdir(root)
        print("Verified review drafts, replay, conflicts, corrections, citations, project, path and editor isolation")

if __name__=="__main__":
    globals()[sys.argv[1]]()
