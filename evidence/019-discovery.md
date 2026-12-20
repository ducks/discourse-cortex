# Infer a read-only graph from ordinary Discourse discussions

Curated associations required authors to annotate topics manually. Extract visible links, quotes and tag overlap on demand and expose the evidence behind each connection. Keep public Meta sampling separate from authenticated category reads.

make lint test live-discovery passed, including CLI and MCP two-hop recall, outsider isolation and write refusal. The viewer build passed. A local snapshot of 36 public Meta topics and 400 posts yielded 21 links, 9 quotes and 39 directed tag suggestions. Searching crawlers reached topic 291383 through 419865 and 414624 with zero lexical matches in the target. Chromium verified navigation and filtering down to 30 direct references. Snapshot data stays outside git.
