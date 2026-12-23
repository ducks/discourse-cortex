"""Package only query labels, public titles, ranks and post numbers."""
import base64
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
private = root / "evidence-private"
snapshot = (private / "meta-expanded.json").read_bytes()
report = json.loads((private / "meta-expanded-report.json").read_text())
if report["sha256"] != hashlib.sha256(snapshot).hexdigest():
    raise ValueError("Rebuild the expanded evaluation first")
topics = json.loads(snapshot)
titles = {t["id"]: t["title"] for t in topics}
modes = ["lexical", "graph", "hybrid", "selective", "explore"]
cases = []
used = set()
for case in report["cases"]:
    hits = {mode: case["hits"][mode] for mode in modes}
    used.update(t for row in hits.values() for t, _ in row)
    if case["expected"]:
        used.add(case["expected"])
    cases.append(dict(query=case["query"], expected=case["expected"], hits=hits))
data = dict(topics=len(topics), posts=sum(len(t["posts"]) for t in topics),
            cases=cases, titles={k: titles[k] for k in sorted(used)})
font = root / "web/node_modules/@fontsource-variable/manrope"
html = (root / "scripts/recall-demo.html").read_text()
html = html.replace("FONT_DATA", base64.b64encode((font/"files/manrope-latin-wght-normal.woff2").read_bytes()).decode())
html = html.replace("REPLAY_DATA", json.dumps(data).replace("<", "\\u003c"))
out = private / "recall-demo.html"
out.write_text(html + "\n<!--\n" + (font / "LICENSE").read_text() + "\n-->\n")
print(out)
