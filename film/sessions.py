import sys, os, json, tempfile, subprocess, uuid
from pathlib import Path
sys.path.insert(0,'scripts')
from live import site,env,call,root,base
if os.environ.get("CORTEX_DISPOSABLE_ORIGIN")!=base.rstrip("/"): raise SystemExit("Set disposable origin")
def rpc(tool,params):
    messages=[{"id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}},{"method":"notifications/initialized"},{"id":2,"method":"tools/call","params":{"name":tool,"arguments":params}}]
    cfg=env(role="editor" if tool=="reinforce" else "writer",category="film",write=tool=="reinforce")
    with tempfile.TemporaryDirectory() as d:
        p=subprocess.run([root/"target/debug/cortex-mcp"],cwd=d,env=cfg,text=True,capture_output=True,check=True,input="".join(json.dumps(dict(m,jsonrpc="2.0"))+"\n" for m in messages))
        assert not os.listdir(d)
    lines=p.stderr.splitlines()
    assert all(" /api/" in l for l in lines)
    hello,out=map(json.loads,p.stdout.splitlines())
    result=out["result"]
    text=result["content"][0]["text"]
    if result.get("isError"):raise RuntimeError(text)
    return json.loads(text),lines
phase=sys.argv[1]
assert phase in ("before","after")
out=Path("film/tmp/"+phase+".json")
out.parent.mkdir(exist_ok=True)
if phase=="after":
    print(rpc("reinforce",dict(topic=site["film_topics"][1],edge=2,delta=1,op=str(uuid.uuid5(uuid.NAMESPACE_URL,"feedback-"+str(site["film"])))))[0])
query="Where does Zephyr run?"
recall,trace=rpc("recall",dict(query=query,mode="graph",explain=True))
graph=call("graph",config=env(category="film"))
print(len(graph["nodes"]),len(graph["edges"]),[(h["excerpt"],h["score"]) for h in recall["hits"]])
assert len(graph["nodes"])==32
assert [h["topicId"] for h in recall["hits"]]==site["film_topics"][:4]
city="Dublin" if phase=="before" else "Oslo"
assert city in recall["hits"][2]["excerpt"]
assert recall["hits"][2]["components"]["lexical"]==0
out.write_text(json.dumps(dict(query=query,graph=graph,hits=recall["hits"],trace=trace),indent=2))
