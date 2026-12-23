"""Export the recorded manual refresh comparison without viewer credentials."""
import base64
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
folder = root / "evidence-private/review-capture"
font = root / "web/node_modules/@fontsource-variable/manrope"
plan = json.loads((root / "tests/refresh-plan.json").read_text())
if plan["actions"] != ["search", "draft", "refresh"]:
    raise ValueError("Unexpected viewer plan")
data = {"plan":plan}
for side, rev in [("before","5580864"),("after","6cd3dd0")]:
    states = json.loads((folder / f"{side}.json").read_text())
    data[side] = {"commit":rev}
    for step in plan["actions"]:
        row = states[step]
        empty = step == "refresh" and side == "before"
        hits = [] if empty else ["Review the deployment checklist.", "See our cluster location.",
                                 "The cluster lives in Helsinki."]
        endpoint = None if step == "draft" else "/graph" if empty else "/search"
        expected = dict(input="Zephyr" if step == "search" else "Unsubmitted",
                        hits=hits, endpoint=endpoint, query="Zephyr" if endpoint == "/search" else None)
        image = row.pop("image")
        if row != expected or not base64.b64decode(image,validate=True).startswith(b"\x89PNG"):
            raise ValueError(f"Unexpected capture for {side} {step}")
        data[side][step] = dict(expected, image=image)
html = (root / "scripts/review-demo.html").read_text()
html = html.replace("FONT_DATA",base64.b64encode((font / "files/manrope-latin-wght-normal.woff2").read_bytes()).decode())
html = html.replace("REPLAY_DATA",json.dumps(data).replace("<","\\u003c"))
out = root / "evidence-private/review-demo.html"
out.write_text(html + "\n<!--\n" + (font / "LICENSE").read_text() + "\n-->\n")
print(out)
