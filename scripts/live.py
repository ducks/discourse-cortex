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
if __name__=="__main__":
    globals()[sys.argv[1]]()
