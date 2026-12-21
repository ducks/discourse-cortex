"""Render an offline review queue. Optional local notes apply only to an exact scan."""
from hashlib import sha256
from html import escape
import json
from pathlib import Path
import re
import sys

raw = Path(sys.argv[1]).read_bytes()
report = json.loads(raw)
notes = {}
if len(sys.argv) > 2:
    review = json.loads(Path(sys.argv[2]).read_text())
    if review["digest"] != sha256(raw).hexdigest():
        raise SystemExit("Report changed. Review again before attaching notes.")
    notes = review["notes"]

def anchor(item, label):
    if not re.fullmatch(r"https://meta\.discourse\.org/t/-/[0-9]+/[0-9]+", item["url"]):
        raise ValueError("Expected a Meta post")
    return f'<a target="_blank" rel="noreferrer" href="{item["url"]}">{escape(label)} ↗</a>'

def source(s):
    print("<section>", anchor(s,s["title"]), "<p>",escape(s["excerpt"]),"</p>")
    follow = s["followup"]
    if follow:
        label = "Accepted reply" if follow["accepted"] else "Author follow-up" if follow["authorReply"] else "Later reply"
        print("<div>",anchor(follow,label),"<p>",escape(follow["excerpt"]),"</p></div>")
    else:
        print("<small>No readable follow-up in sample</small>")
    print("</section>")

print("""<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Cortex / Connections to review</title>
<style>
body{background:#08141c;color:#eaf4f3;margin:48px auto;padding:0 5vw;max-width:1040px;font:17px/1.55 system-ui}
h1,h2{line-height:1.16;margin:12px 0}h1{font-size:clamp(33px,5vw,54px);letter-spacing:-.04em}
article{background:#0e202d;padding:26px;margin:22px 0;border:1px solid #294754;border-radius:14px}
small,summary{color:#78ead1;font:600 13px/1.6 monospace}
p{margin:10px 0}summary{cursor:pointer;margin-top:20px}main{display:grid;grid-template-columns:1fr 1fr;gap:25px}
section{min-width:0;overflow-wrap:anywhere;color:#b3c8d2;font-size:15px;padding-top:18px}
a{color:#94d8ff;text-decoration:none;font-weight:650}a:hover{text-decoration:underline}
div{border-left:2px solid #78ead1;padding-left:15px}aside{color:#aac0ce;font-size:14px;margin:12px 0}
@media(max-width:690px){main{display:block}article{padding:18px}}
</style><small>CORTEX &nbsp; / &nbsp; DISCOURSE META &nbsp; / &nbsp; LOCAL DRAFT</small>
<h1>Connections to review</h1>""")
print(f'{int(report["topics"])} topics · {int(report["pairs"]):,} pairs · {len(report["drafts"])} proposals')
print("<aside>Based on a partial public snapshot. Links open the original posts. Missing references can occur outside the sample. No findings were posted.</aside>")
for i, draft in enumerate(report["drafts"],1):
    a,b = draft["sources"]
    key = f'{a["id"]}-{b["id"]}'
    status,title,note = notes.get(key,["Unreviewed",a["title"]+" / "+b["title"],"Check whether the two openers describe the same need. Look for conflicting outcomes in replies."])
    print(f'<article id="pair-{key}"><small>{i:02d} &nbsp; / &nbsp; {escape(status.upper())}</small><h2>{escape(title)}</h2><p>{escape(note)}</p>')
    overlap = "Shared participant" if draft["sharedParticipant"] else "No shared participant observed"
    print("<aside>",overlap," · ",escape(", ".join(draft["terms"])),"</aside>")
    print("<details", "open" if i==1 else "","><summary>Inspect both sources</summary><main>")
    source(a)
    source(b)
    print("</main></details></article>")
