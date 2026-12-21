"""Build a standalone local explorer from the JSON emitted by cortex code."""
import json
from pathlib import Path
import sys

graph = json.load(sys.stdin)
if "nodes" not in graph:
    raise SystemExit("Expected a full cortex code graph")
template = Path(__file__).with_name("code_map.html").read_text()
print(template.replace("/*GRAPH*/", json.dumps(graph).replace("<", r"\u003c")))
