# Reuse discovery indexes across verified forum snapshots

Repeated queries rebuilt evidence and tokenized every post. Retain per-topic postings in the viewer and MCP session and serve the discovery graph and hits from one verified snapshot. Drop removed topics and rebuild connections when evidence changes.

make lint test live-index live-discovery test-viewer passed. A running viewer matched fresh CLI reads across edits, deletion, revocation and restoration. The release example compared 25 queries on 36 public Meta topics and 400 posts. Identical results took a median 112.12 ms with a fresh index and 0.72 ms with reuse, excluding network and decoding. A repeat measured 149.65 ms and 0.87 ms. These are local processing measurements only.
