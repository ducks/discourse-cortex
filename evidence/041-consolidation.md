# Consolidate and expire learned associations

make lint test live-learning eval-meta eval-expanded passed with 41 Rust tests, one ignored live MCP test and five Python regressions. The disposable Discourse test verified that repeating a selection under one editor preserves the score. Synthetic event sequences checked independent editors, half-life and expiry.

The same 24 labeled positive queries ran on both local snapshots. Top-five counts on 36 topics were 19 lexical, 20 graph, 21 hybrid and 22 explore.

| Mode on 150 topics and 1,464 posts | First | Top five | MRR@5 |
|---|---:|---:|---:|
| Lexical | 11 | 15 | 0.5243 |
| Graph | 10 | 17 | 0.5292 |
| Hybrid | 12 | 20 | 0.6472 |
| Explore | 13 | 19 | 0.6458 |

All four modes returned results on all four absent queries in the larger snapshot. The query “collaboratively edit a post” put 167583 first under hybrid and outside the graph top five. Meta has no confirmed-use history here. These numbers measure retrieval on ordinary forum content. They cannot establish whether learning helps real users.
