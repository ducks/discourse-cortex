from live import base, call, env, fixture, root, site
import json, os, subprocess, sys, tempfile, time, uuid, re

assert os.environ.get("CORTEX_DISPOSABLE_ORIGIN")==base.rstrip("/")
private=root/"evidence-private"
state=private/f"run-{site['demo']}.json"
report=json.loads(state.read_text()) if state.exists() else {
    "origin":base,"category":site["demo"],"op":str(uuid.uuid4()),"checks":[],"sessions":[]}
query={"query":"Parcel deployment region"}
def save():
    state.write_text(json.dumps(report,indent=2)+"\n")
def check(name,ok):
    if not ok:
        raise RuntimeError(name)
    print("PASS",name,flush=True)
    if name not in report["checks"]:
        report["checks"].append(name)
    save()
def cfg(role="writer",write=False):
    return env(role=role,category="demo",write=write)
def mcp(name,args):
    requests=[{"method":"initialize","params":{"protocolVersion":"2024-11-05"}},
              {"method":"notifications/initialized"},
              {"method":"tools/call","params":{"name":name,"arguments":args}}]
    for i,r in enumerate(requests):
        r["jsonrpc"]="2.0"
        if i!=1:
            r["id"]=i
    start=time.monotonic()
    with tempfile.TemporaryDirectory() as cwd:
        proc=subprocess.run([root/"target/debug/cortex-mcp"],env=cfg(write=name!="recall"),
            input="".join(json.dumps(r)+"\n" for r in requests),text=True,capture_output=True,
            cwd=cwd,check=True,timeout=40)
        assert not os.listdir(cwd)
    trace=proc.stderr.splitlines()
    assert trace and all(re.fullmatch(r"(GET /api/(sessions/current|topic-summaries|discussions/\d+(/posts)?)|POST /api/discussions)",line) for line in trace)
    report["sessions"].append({"tool":name,"ms":round((time.monotonic()-start)*1000),"requests":trace})
    save()
    hello,response=map(json.loads,proc.stdout.splitlines())
    assert hello["result"]["serverInfo"]["name"]=="discourse-cortex" and response["id"]==2
    result=response["result"]
    text=result["content"][0]["text"]
    if result.get("isError"):
        raise RuntimeError(text)
    return json.loads(text)
def seed():
    report["doctor"]=call("doctor",site["demo_sentinel"],config=cfg())
    call("doctor",site["demo_sentinel"],config=cfg("outsider"),error="access_denied")
    check("sentinel denied to outsider",True)
    if "receipt" not in report:
        check("empty category recall",call("recall",query["query"],"--json",config=cfg())["hits"]==[])
        receipt=mcp("remember",{"title":"Parcel service deployment region "+str(site["demo"]),"text":"Parcel runs in Dublin.","source":"deployment review 2026-12-20","op":report["op"]})
        report["receipt"]=receipt
        check("published",receipt["status"]=="published")
    before=mcp("recall",query)
    report["before"]=before
    check("fresh reader cites Dublin",len(before["hits"])==1 and before["hits"][0]["excerpt"]=="Parcel runs in Dublin." and before["hits"][0]["postNumber"]==1 and before["hits"][0]["url"]==report["receipt"]["url"])
def reply(role):
    r=report["receipt"]
    subprocess.run(["node","scripts/browser.cjs",r["url"],role],check=True)
    posts=call("inspect",r["topicId"],config=cfg())["posts"]
    return next(p for p in posts if p["userId"]==site[role]["id"])
def verify():
    if "before" not in report:
        seed()
    r=report["receipt"]
    post=reply("editor")
    after=mcp("recall",query)
    report["after"]=after
    hit=after["hits"][0]
    check("same topic, fresh reader cites editor reply",len(after["hits"])==1 and hit["topicId"]==r["topicId"] and hit["postId"]==post["id"] and hit["postNumber"]==post["postNumber"] and hit["url"]==base+f't/-/{r["topicId"]}/{post["postNumber"]}' and hit["excerpt"]=="Parcel runs in Oslo." and "Dublin" not in json.dumps(after))
    check("no match for obsolete assertion",mcp("recall",{"query":"Dublin"})["hits"]==[])
    try:
        fixture("revoke")
        check("revocation leaves no context",mcp("recall",query)=={"status":"ok","truncated":False,"hits":[]})
    finally:
        fixture("restore")
    untrusted=reply("visitor")
    check("Paris ignored after restore",untrusted["postNumber"]>post["postNumber"] and mcp("recall",query)==after)
    check("exactly one topic for operation",call("list",config=cfg())==sorted([r["topicId"],site["demo_sentinel"]]))
    from edit import edit
    try:
        edit(hit["postId"],"Bergen")
        edited=mcp("recall",query)
        check("same post edited via Ember-enabled forum",edited["hits"][0]["postId"]==hit["postId"] and edited["hits"][0]["excerpt"]=="Parcel runs in Bergen.")
    finally:
        edit(hit["postId"],"Oslo")
    check("same post restored",mcp("recall",query)==after)
    report["edit_fixture"]="Ember-enabled forum on port 4593, same editor and post ID"
    report["browser"]="Chromium, headless starter, editor and visitor"
    save()
    (root/"evidence/demo.json").write_text(json.dumps(report,indent=2)+"\n")
if __name__=="__main__":
    {"seed":seed,"verify":verify}[sys.argv[1]]()
