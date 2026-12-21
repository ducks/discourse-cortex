"""Replay a known recovery mutation on the disposable headless fixture."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import uuid

root = Path(__file__).resolve().parents[1]
viewer = Path("web/src/routes/+page.svelte")
cli = root / "target/debug/cortex"
probe = root / "scripts/test-refresh.cjs"
marker = "CORTEX_PROBE dropped-change "
original = "if(id===watch && !stopped)load(!!activeQuery,activeQuery);"
mutant = "if(id===watch && !stopped)load(false);"


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def classify(code, stdout):
    markers = [line for line in stdout.splitlines() if line.startswith("CORTEX_PROBE ")]
    if code == 42 and markers == [marker + "graph-only"]:
        return "graph-only"
    if code == 0 and markers == [marker + "search-and-watch"]:
        return "search-and-watch"
    raise RuntimeError(f"Inconclusive browser run (exit {code})")


def run_browser(directory):
    result = subprocess.run(["node", probe, "--probe", directory], cwd=root,
                            text=True, stdout=subprocess.PIPE, timeout=420)
    outcome = classify(result.returncode, result.stdout)
    print("Browser observed", outcome, flush=True)
    return outcome


def review(directory, env=None):
    args = [cli, "review", "--diff", "--path", viewer, "--repo", root.parent / "commons"]
    if env is not None:
        args.append("--memory")
    return json.loads(subprocess.check_output(args, cwd=directory, env=env, timeout=120))


def precedent(report):
    matches = [item for item in report["related"]
               if item["from"].endswith("/spec:016-refresh")
               and item["key"] == "commons/spec:004-delivery"]
    require(len(matches) == 1, "Expected one refresh to delivery precedent")
    edge = matches[0]
    require(any(t["project"] == "commons" and t["commit"] == edge["implementation"]
                and t["path"] == "tests/delivery.py" for t in report["tests"]),
            "No pinned delivery test in review")
    return edge


def record(directory, report_path, edge, evidence):
    import live
    live.fixture("review")
    live.site.update(json.loads((root / "evidence-private/site.json").read_text()))
    args = ["review-decision", "--report", report_path, "--path", viewer,
            "--from", edge["from"], "--related", edge["key"], "--verdict", "accepted",
            "--finding", "Synthetic recovery check reproduced loss of the active query.",
            "--reason", f"Disposable control at {evidence['head']} with load(false) requested only the graph. "
            f"The unchanged viewer restored the search and resumed watching. "
            f"Precedent: commons tests/delivery.py at {edge['implementation']}. "
            f"Browser probe blob {evidence['probeBlob']}.", "--op", evidence["op"], "--publish"]
    cfg = live.env(category="review", write=True)
    receipt = live.call(*args, config=cfg)
    require(receipt["status"] == "published", "Decision was not published")
    reader = live.env(category="review") | {"PATH": os.environ["PATH"]}
    updated = precedent(review(directory, reader))
    require(updated["feedback"]["accepted"] == [receipt["topicId"]]
            and updated["score"] > edge["score"], "Decision did not raise the cited score")
    return {"receipt": receipt, "before": edge["score"], "after": updated["score"]}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--record", action="store_true", help="Create a fresh disposable review category and verify feedback")
    args = parser.parse_args()
    require(os.environ.get("CORTEX_DISPOSABLE_ORIGIN") == "http://127.0.0.1:4591",
            "Set the disposable fixture origin")
    os.chdir(root)
    out = root / "evidence-private" / "regressions" / str(uuid.uuid4())
    out.mkdir(parents=True, mode=0o700)
    with tempfile.TemporaryDirectory() as temp:
        directory = Path(temp) / root.name
        subprocess.run(["git", "clone", "-q", "--local", root, directory], check=True)
        subprocess.run(["git", "branch", "arf", "origin/arf"], cwd=directory, check=True)
        (directory / "web/node_modules").symlink_to(root / "web/node_modules")
        page = directory / viewer
        text = page.read_text()
        require(text.count(original) == 1, "Recovery hook changed")
        page.write_text(text.replace(original, mutant))
        report = review(directory)
        edge = precedent(report)
        saved = out / "review.json"
        saved.write_text(json.dumps(report, indent=2))
        print("Selected", edge["from"], edge["key"], flush=True)
        blob = subprocess.check_output(["git", "hash-object", probe], text=True).strip()
        evidence = {"op": out.name, "head": report["head"], "probeBlob": blob,
                    "mutation": mutant, "precedent": edge["implementation"]}
        for name, expected in [("control", "graph-only"), ("baseline", "search-and-watch")]:
            if name == "baseline":
                page.write_text(text)
            with (out / (name + ".log")).open("w") as log:
                subprocess.run(["npm", "--prefix", "web", "run", "build"], cwd=directory,
                               stdout=log, stderr=subprocess.STDOUT, timeout=240, check=True)
            evidence[name] = run_browser(directory)
            require(evidence[name] == expected, f"Unexpected {name} behavior")
        require(blob == subprocess.check_output(["git", "hash-object", probe], text=True).strip(),
                "Probe changed during replay")
        if args.record:
            page.write_text(text.replace(original, mutant))
            evidence["feedback"] = record(directory, saved, edge, evidence)
        (out / "result.json").write_text(json.dumps(evidence, indent=2) + "\n")
        print(out / "result.json")


if __name__ == "__main__":
    main()
