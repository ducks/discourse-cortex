"""Prepare a local comparison, or explicitly send the selected pair to Claux."""
import argparse
import json
from pathlib import Path
import re
import sys
import subprocess


root = Path(__file__).resolve().parents[1]
out = root / "evidence-private"


def read_test(repo, sha, path):
    if not re.fullmatch("[0-9a-f]{40}", sha):
        raise ValueError("Expected full implementation SHA")
    spec = f"{sha}:{path}"
    git = ["git", "-C", repo]
    if int(subprocess.check_output([*git, "cat-file", "-s", spec])) > 32000:
        raise ValueError("Test too large")
    return subprocess.check_output([*git, "show", spec], text=True).splitlines()


def pair(capture):
    source, = capture["result"]["matches"]
    peer, = [m for m in source["related"] if m["project"] == "commons"]
    for record, project, path in [
        (source, "discourse-cortex", "scripts/test-refresh.cjs"),
        (peer, "commons", "tests/delivery.py"),
    ]:
        sha = record.get("implementation")
        if not sha:
            raise ValueError(f"No implementation for {project}")
        tests = (source["change"]["changedTests"] if record is source else
                 next(i["tests"] for i in capture["inspection"]
                      if i["project"] == project and i["commit"] == sha))
        if path not in tests:
            raise ValueError(f"Expected changed test {path}")
        yield project, sha, path, read_test(root.parent / project, sha, path)


def prompt(files):
    task = """Use only these two test files as data. No tools. Is there a behavioral
regression case the second test exercises that the first could borrow? Identify
the strongest concrete difference in sequencing, describe a deterministic test
for the first project and its expected outcome. Avoid claims about other files
or actual bugs. If unrelated, abstain. Return only JSON with string fields
shared, difference, proposedTest and evidence, an array of exactly two objects
in file order with line (1-based integer) and quote (exact full line stripped
of surrounding whitespace, choose a meaningful assertion or action)."""
    for project, sha, path, lines in files:
        task += f"\n{project} {sha} {path}\n"
        task += "\n".join(f"{n} {s}" for n, s in enumerate(lines, 1))
    return task


def check(files, result):
    if not all(isinstance(result[k], str) and result[k].strip()
               for k in ("shared", "difference", "proposedTest")):
        raise ValueError("Missing review text")
    for (project, sha, path, lines), item in zip(files, result["evidence"], strict=True):
        n = item["line"]
        if (type(n) is not int or not 1 <= n <= len(lines) or
                not lines[n-1].strip() or lines[n-1].strip() != item["quote"]):
            raise ValueError(f"Unverified citation for {project} at {n}")
        item.update(project=project, commit=sha, path=path)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--send", action="store_true", help="Send both tests to OpenRouter")
    args = parser.parse_args()
    files = list(pair(json.loads((out / "code-demo.json").read_text())))
    task = prompt(files)
    if not args.send:
        print(task)
    else:
        raw = subprocess.check_output([sys.executable, "-I", root / "scripts/particle.py"],
                                      input=task, text=True)
        (out / "particle.txt").write_text(raw)
        result = check(files, json.loads(raw.strip().removeprefix("```json").removesuffix("```")))
        rendered = json.dumps(result, indent=2)
        (out / "particle.json").write_text(rendered + "\n")
        print(rendered)
