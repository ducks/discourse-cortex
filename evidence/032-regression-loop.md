# Controlled recovery replay

Ran `make regression-loop` on the disposable headless forum. The local
viewer at 56e5ab7 was copied into a temporary clone. The review selected
016-refresh and Commons 004-delivery, with tests/delivery.py at 4a02629.
The Chromium probe blob was f87bd4ce97006c16918ece1f31dba77ff108bd2c.

- The altered handler issued a graph-only request after the dropped change.
- The unaltered handler searched for Zephyr, rendered Bergen, matched fresh
  CLI reads and resumed idle event polling.
- The fixture recorded the synthetic result as topic 192, post 296. A fresh
  review cited that topic and changed the score from 0.689244 to 0.861555.

The fixture emitted its thread allocation warning while reporting a category
query. The fixture, browser comparisons and publication checks completed.
The result is specific to the scripted mutation. No new bug was discovered.
No model was called. Raw reports stay local under evidence-private/regressions.

`make lint test` passed with 33 Rust tests and two Python checks. The separate
MCP integration remained ignored. The browser probe exits after polling
resumes, before the ordinary refresh suite's offline and revocation cases.
