"""Compare the same bounded viewer test against two builds of a trusted checkout."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

from regression import root, viewer, probe, require


def outcome(code, stdout):
    signals = [line for line in stdout.splitlines() if line.startswith("CORTEX_PLAN ")]
    if code == 42 and signals == ["CORTEX_PLAN graph-only"]:
        return "graph-only"
    if code == 0 and signals == ["CORTEX_PLAN passed"]:
        return "passed"
    raise RuntimeError(f"Inconclusive viewer probe (exit {code})")


def run(directory, plan, side=None):
    subprocess.run(["npm", "--prefix", "web", "run", "build"], cwd=directory,
                   check=True, timeout=240, stdout=subprocess.DEVNULL)
    env = os.environ.copy()
    env.pop("CORTEX_CAPTURE", None)
    if side:
        env["CORTEX_CAPTURE"] = side
    result = subprocess.run(["node", probe, "--plan", plan, directory], cwd=root, env=env,
                            stdout=subprocess.PIPE, text=True, timeout=300)
    print(result.stdout, flush=True)
    return outcome(result.returncode, result.stdout)


def compare(plan, base, capture=False):
    require(os.environ.get("CORTEX_DISPOSABLE_ORIGIN") == "http://127.0.0.1:4591",
            "Set the disposable fixture origin")
    sha = subprocess.check_output(["git", "rev-parse", "--verify", "--end-of-options",
                                   base + "^{commit}"], cwd=root, text=True).strip()
    if capture:
        require(sha.startswith("5580864"), "Demo requires the original viewer")
        candidate = subprocess.check_output(["git", "show", f"6cd3dd0:{viewer}"], cwd=root)
    else:
        candidate = (root / viewer).read_bytes()
    with tempfile.TemporaryDirectory() as temp:
        directory = Path(temp) / "viewer"
        frozen = Path(temp) / "plan.json"
        frozen.write_bytes(plan.read_bytes())
        subprocess.run(["git", "clone", "--quiet", "--local", "--no-checkout", root, directory],
                       check=True)
        subprocess.run(["git", "checkout", "--quiet", "--detach", sha], cwd=directory, check=True)
        (directory / "web/node_modules").symlink_to(root / "web/node_modules")
        page = directory / viewer
        require(page.read_bytes() != candidate, "Viewer is identical to the selected base")
        before = run(directory, frozen, "before" if capture else None)
        page.write_bytes(candidate)
        after = run(directory, frozen, "after" if capture else None)
        require((before, after) == ("graph-only", "passed"), "No verified recovery improvement")
        print(json.dumps({"base": sha, "before": before, "after": after}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("plan", type=Path)
    parser.add_argument("--base", default="HEAD", help="Trusted local revision to compare against")
    parser.add_argument("--capture-demo", action="store_true", help="Use the pinned fix and record both builds")
    args = parser.parse_args()
    compare(args.plan, args.base, args.capture_demo)
