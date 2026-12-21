# Review memory

`make lint test` passed. The separate MCP integration remained ignored.
`CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591 make live-review_memory`
passed against the disposable headless forum. The fixture runner logged
a thread allocation warning while reporting a category query on both runs.
It returned success and the subsequent reads and writes passed.

The live test used a temporary Git repository and a new restricted category.
It published two synthetic verdicts, checked read-only denial, replay and
changed-content conflicts, and matched URLs against publication receipts.
A correction changed the returned rationale and citation. Changing the
editor list, selected path or project name excluded the decisions. The
local preview contained the patch without the private rationale. The
decision draft contained no patch. No model request was needed.
