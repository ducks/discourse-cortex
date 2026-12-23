"""Score topic and opening-post ranks without publishing the captured forum."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
labels = json.loads((root/"tests/meta-queries.json").read_text())
snapshot = Path(sys.argv[1]).read_bytes()
digest = hashlib.sha256(snapshot).hexdigest()
expanded = sys.argv[2:] == ["--expanded"]
if not expanded and digest != labels["sha256"]:
    raise SystemExit("Snapshot differs from labeled capture. Supply the original or relabel a new pilot.")
topics = json.loads(snapshot)
if expanded:
    baseline = (root/"evidence-private/meta.json").read_bytes()
    if hashlib.sha256(baseline).hexdigest() != labels["sha256"]:
        raise SystemExit("Original capture changed")
    pilot = json.loads(baseline)
    if len(topics)<=len(pilot) or topics[:len(pilot)]!=pilot:
        raise SystemExit("Expected the original topics followed by new ones")
ids = {t["id"] for t in topics if t["posts"][0]["number"] == 1}
cases = labels["cases"]
if any(t is not None and t not in ids for _, _, t in cases):
    raise SystemExit("Expected topic or opening post missing")
queries = [q for _, q, _ in cases]
if len(set(queries)) != len(cases) or any(len(q.splitlines()) != 1 for q in queries):
    raise SystemExit("Expected unique single-line queries")
proc = subprocess.run([root/"target/debug/examples/eval_meta"], text=True, check=True,
                      input=json.dumps(topics)+"\n"+"\n".join(queries)+"\n", stdout=subprocess.PIPE)
rankings = [json.loads(line) for line in proc.stdout.splitlines()]
modes = ["lexical", "graph", "hybrid", "explore", "selective", "pinned", "guarded"]

def rank(hits, target):
    return next((i for i, (t, _) in enumerate(hits, 1) if t == target), None)

rows = []
for (kind, q, target), result in zip(cases, rankings, strict=True):
    row = dict(kind=kind, query=q, expected=target, hits=result)
    row["ranks"] = {m:rank(result[m], target) for m in modes}
    if result["pinned"][:1] != result["lexical"][:1]:
        raise ValueError("First match changed")
    for mode in modes:
        topics_returned = [t for t, _ in result[mode]]
        if len(set(topics_returned)) != len(topics_returned) or len(topics_returned)>5:
            raise ValueError("Invalid ranking")
    rows.append(row)

def metrics(rows, mode):
    ranks = [r["ranks"][mode] for r in rows]
    return dict(top5=sum(bool(i) for i in ranks), first=sum(i==1 for i in ranks),
                mrr5=round(sum(1/i for i in ranks if i)/len(rows),4),
                opener=sum([r["expected"],1] in r["hits"][mode] for r in rows))

summary = {}
for kind in ["direct","paraphrase","related","all"]:
    group = [r for r in rows if r["expected"] and kind in (r["kind"],"all")]
    summary[kind] = dict(count=len(group), **{m:metrics(group,m) for m in modes})
absent = [r for r in rows if not r["expected"]]
summary["absent"] = dict(count=len(absent), **{m:sum(bool(r["hits"][m]) for r in absent) for m in modes})
report = dict(sha256=digest, topics=len(topics), summary=summary, cases=rows)
filename = "meta-expanded-report.json" if expanded else "meta-report.json"
(root/"evidence-private"/filename).write_text(json.dumps(report,indent=2)+"\n")
for group, values in summary.items():
    print(group, values)
for r in rows:
    if len(set(r["ranks"].values()))>1:
        print(r["query"],r["ranks"])
