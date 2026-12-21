"""Print a fresh MCP lookup, then inspect the Git commit of each suggestion."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
roots = {name: root.parent/name for name in ["discourse-cortex", "squeal", "commons", "arf", "llm-mux"]}
location = sys.argv[1] if len(sys.argv)>1 else "discourse-cortex/src/events.rs:90"
request = {"jsonrpc":"2.0","id":1,"method":"tools/call","params":{
    "name":"code_why","arguments":{"value":location}}}
cmd = [root/"target/debug/cortex-code-mcp"]
for repo in roots.values():
    cmd.extend(["--repo",repo])
print("Configured repositories  /  " + "  ·  ".join(roots))
print("Fresh process  /  Empty working directory")
print(json.dumps(request),flush=True)
with tempfile.TemporaryDirectory() as empty:
    reply = subprocess.check_output(cmd, input=json.dumps(request)+"\n",text=True,
                                    cwd=empty,env={"PATH":os.environ["PATH"]},timeout=120)
response = json.loads(reply)
if "error" in response or response["result"].get("isError"):
    raise SystemExit(reply)
data = json.loads(response["result"]["content"][0]["text"])
capture = {"request":request,"result":data,"inspection":[]}
print("\nBlame  / ", data["origin"]["commit"][:12],data["origin"]["path"])
if not data["matches"]:
    print("No matching ARF record.")
for source in data["matches"]:
    print("\n",source["key"]," · ",source["scope"],sep="")
    print(source["metadata"]["why"])
    for match in source["related"]:
        project = match["project"]
        print("\nSuggested  / ",project,match["source"])
        print("Terms  / ",", ".join(match["suggestion"]["terms"]))
        print(match["metadata"]["why"])
        sha = match.get("implementation")
        if not sha:
            print("No declared implementation commit")
            continue
        files = subprocess.check_output(["git","-C",roots[project],"diff-tree","--root","-r",
                                         "--no-commit-id","--name-only","-z",sha],text=True)
        tests = [p for p in files.split("\0") if p.startswith(("tests/","spec/","test/","scripts/test-"))]
        capture["inspection"].append(dict(project=project,commit=sha,tests=tests))
        print("Git inspection  / ",sha[:12])
        for path in tests:
            print("   ",path)
out=root/"evidence-private"
out.mkdir(exist_ok=True)
(out/"code-demo.json").write_text(json.dumps(capture,indent=2)+"\n")
