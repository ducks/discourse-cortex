# Recall replay validation

Lint, 42 Rust tests and five Python regressions passed. One live MCP test
remained ignored. Both Meta evaluations completed. The browser test
compared all 140 ranked lists to the expanded report, checked the shared
edits link and mobile width, and observed no external requests. Captured
an 11.6 second MP4 walkthrough with both introductory sections visible throughout and the first query change visible by 1.8 seconds. The browser test also verified that a query change updates the summary while preserving totals for each method.

| Snapshot | Hybrid top five | Selective top five | Hybrid empty on absent | Selective empty on absent |
|---|---:|---:|---:|---:|
| 36 topics | 21/24 | 18/24 | 1/4 | 4/4 |
| 150 topics | 20/24 | 20/24 | 0/4 | 4/4 |

The smaller snapshot illustrates false abstentions. Keep selective opt-in.
The two runs share labels. Neither provides an independent quality estimate.
