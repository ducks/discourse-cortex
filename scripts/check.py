import json
import math
from pathlib import Path
import sys
import tomllib


def check(condition, message):
    if not condition:
        raise SystemExit(message)


for example in Path("docs/protocol.md").read_text().split("```json\n")[1:]:
    json.loads(example.split("```")[0])

specs = {}
rows = []
for path in sorted(Path(".arf/specs").glob("*.arf")):
    task = tomllib.loads(path.read_text())
    name = path.stem
    ctx = task["context"]
    check(name == ctx["id"], path)
    check(int(name.split("-")[0]) == len(specs) + 1, name)
    check(ctx["status"] in {"planned", "in_progress", "blocked", "complete"}, name)
    check(ctx["branch"] == f"feature/{name}", name)
    check(all(task[k].strip() for k in ("what", "why", "how", "backup")), path)
    check(Path(ctx["spec"]).is_file(), path)
    check(ctx["acceptance"] and ctx["validation"] and ctx["evidence"], path)
    deps = ctx["depends_on"]
    check(all(d in specs for d in deps), f"{name} has missing or forward dependencies")
    if ctx["status"] == "complete":
        check(all(Path(f).is_file() for f in ctx["evidence"]), name)
        check(all(specs[d]["status"] == "complete" for d in deps), name)
    specs[name] = ctx
    prereqs = ", ".join(d[:3] for d in deps) or "none"
    rows.append(f"| `{ctx['branch']}` | {task['what']} | {prereqs} | `{ctx['validation'][0]}` |")

check(len(specs) >= 18, "Missing ARF specs. Run arf init with the project arf branch available.")
cases = json.loads(Path("tests/cases.json").read_text())
check(len({case["id"] for case in cases}) == len(cases) >= 13, "Duplicate or missing cases")
for case in cases:
    check(1 <= case["task"] <= len(specs) and case["when"] and case["expect"], case)
    graph = case["given"]
    if isinstance(graph, dict):
        scores = [0.0] * len(case["expect"]["scores"])
        scores[graph["seed"] - 1] = 1.0
        frontier = scores.copy()
        edges = graph["edges"]
        for _ in range(2):
            following = [0.0] * len(scores)
            for source, target, weight in edges:
                total = sum(w for u, _, w in edges if u == source)
                following[target - 1] += 0.4 * frontier[source - 1] * weight / total
            scores = [a + b for a, b in zip(scores, following)]
            frontier = following
        check(all(math.isclose(a, b, abs_tol=1e-6) for a, b in zip(scores, case["expect"]["scores"])), case)

plan = Path("docs/plan.md")
body = """# Implementation order

Each row is a separate branch. Run `arf spec show 001-workspace` for the first task. See the ARF status and evidence for each task. See specs 011 and 015 for feedback and the viewer. The remaining planned commands are future implementation targets.

- 001 through 008 deliver the forum-backed memory demo. Stop here to review the actual answer and its citation.
- 009 through 012 add associations, activation, feedback and summaries. The viewer can start immediately after 010.
- 013, 014 and 017 measure whether extra complexity helps. 015 and 016 cover the network UI and refresh.
- 018 rehearses recovery and packaging. Optional experiments need a documented outcome even if disabled.

| Branch | Deliverable | Requires | Acceptance command |
|---|---|---|---|
""" + "\n".join(rows) + "\n"
if sys.argv[1:] == ["--write"]:
    plan.write_text(body)
check(plan.read_text() == body, "Stale plan. Run make plan.")
print(f"{len(specs)} tasks, {len(cases)} cases, graph examples and plan index validated")
