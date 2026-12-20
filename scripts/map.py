"""Render a public Meta graph locally without embedding post bodies or user IDs."""
import json
import sys
from pathlib import Path

graph = json.load(sys.stdin)
if graph.get("source") != "inferred" or not graph["nodes"]:
    raise ValueError("Expected a nonempty discovery graph")
for n in graph["nodes"]:
    if n["url"] != f"https://meta.discourse.org/t/-/{int(n['topicId'])}":
        raise ValueError("Expected a public Meta topic")
html = Path(__file__).with_name("map.html").read_text()
html = html.replace("/*INITIAL*/", str(int(sys.argv[1])) if len(sys.argv)>1 else "0")
print(html.replace("/*GRAPH*/", json.dumps(graph).replace("<", r"\u003c")))
