# Implementation order

Each row is a separate branch. Run `arf spec show 001-workspace` for the first task. See the ARF status and evidence for each task. See specs 011 and 015 for feedback and the viewer. The remaining planned commands are future implementation targets.

- 001 through 008 deliver the forum-backed memory demo. Stop here to review the actual answer and its citation.
- 009 through 012 add associations, activation, feedback and summaries. The viewer can start immediately after 010.
- 013, 014 and 017 measure whether extra complexity helps. 015 and 016 cover the network UI and refresh.
- 018 rehearses recovery and packaging. Optional experiments need a documented outcome even if disabled.

| Branch | Deliverable | Requires | Acceptance command |
|---|---|---|---|
| `feature/001-workspace` | Bootstrap the Rust client and configuration | none | `cargo test --locked --test config` |
| `feature/002-doctor` | Prove authenticated access to headless Discourse | 001 | `make live-doctor` |
| `feature/003-reader` | Read complete permission-scoped discussions | 002 | `make live-reader` |
| `feature/004-memory` | Publish and recognize one durable memory | 003 | `make live-remember` |
| `feature/005-corrections` | Resolve edits and correction replies | 004 | `make live-corrections` |
| `feature/006-recall` | Return bounded cited context from a cold start | 005 | `make live-recall` |
| `feature/007-mcp` | Serve the first three tools over stdio | 006 | `make live-mcp` |
| `feature/008-demo` | Prove the human correction loop on one forum | 007 | `make demo-verify` |
| `feature/009-links` | Persist directed associations as visible replies | 008 | `make live-links` |
| `feature/010-activation` | Traverse two hops with an explanation | 009 | `cargo test --locked --test activation` |
| `feature/011-feedback` | Learn bounded edge preferences from explicit feedback | 010 | `make live-feedback` |
| `feature/012-reflect` | Produce inspectable summaries with evidence | 008 | `make live-reflect` |
| `feature/013-evaluation` | Measure retrieval against labeled questions | 010, 011, 012 | `make eval` |
| `feature/014-embeddings` | Test local semantic retrieval as an optional feature | 013 | `make eval-semantic` |
| `feature/015-viewer` | Visualize the same recall as a navigable network | 010 | `make test-viewer` |
| `feature/016-refresh` | Refresh views without relying on event delivery | 015 | `make live-refresh` |
| `feature/017-learning` | Evaluate a learned ranker against fixed propagation | 013, 014 | `make eval-ranker` |
| `feature/018-release` | Verify recovery and package a reproducible demo | 016, 017 | `make verify-release` |
| `feature/019-discovery` | Infer a read-only network from ordinary discussions | 010 | `make live-discovery` |
| `feature/020-index` | Reuse discovery signals and term postings across searches | 019 | `make live-index` |
| `feature/021-meta-evaluation` | Measure topic discovery on a fixed public forum snapshot | 020 | `make eval-meta` |
| `feature/022-meta-sample` | Expand anonymous Meta captures and repeat the discovery pilot | 021 | `make eval-expanded` |
| `feature/023-investigate` | Surface uncited connections from a public discussion snapshot | 022 | `make investigate` |
| `feature/024-code` | Connect ARF specifications and reasoning records to Git history | 023 | `cargo test --locked --test code` |
| `feature/025-inline-arf` | Read ARF folders committed alongside code | 024 | `cargo test --locked --test code` |
| `feature/026-workspace` | Search multiple repository histories and propose cross-project connections | 025 | `cargo test --locked --test code` |
| `feature/027-code-demo` | Demonstrate one committed line leading to a cross-project test | 026 | `make code-demo` |
| `feature/028-review` | Compare two pinned regression tests with an opt-in model review | 027 | `python3 film/test_review.py` |
| `feature/029-diff-review` | Trace tracked changes to decisions and review the patch against historical tests | 028 | `make lint test` |
| `feature/030-review-memory` | Save human review verdicts in Discourse and recall them by project and path | 029 | `make lint test` |
| `feature/031-review-ranking` | Rank cross-project review suggestions with trusted verdicts | 030 | `make lint test` |
| `feature/032-regression-loop` | Replay a dropped notification and verify the resulting review feedback | 031 | `make regression-loop` |
| `feature/033-generated-probe` | Generate and replay a bounded viewer test for active search refresh | 032 | `make compare-refresh` |
| `feature/034-review-demo` | Show the generated refresh test in a portable side-by-side replay | 033 | `make review-demo` |
| `feature/035-society` | Run a matched repeated prisoner's dilemma with four kinds of memory | 034 | `make lint test` |
| `feature/036-cross-category` | Recall trusted memories across explicitly selected Discourse categories | 035 | `make lint test` |
| `feature/037-incremental-index` | Refresh only affected discovery graph rows | 036 | `make lint test` |
| `feature/038-hybrid-recall` | Blend BM25, activation and personalized PageRank | 037 | `make lint test` |
| `feature/039-confirmed-use` | Learn associations from confirmed useful sets | 038 | `make lint test` |
| `feature/040-term-discovery` | Infer candidate relationships from rare shared terms | 039 | `make lint test` |
| `feature/041-consolidation` | Consolidate and expire learned associations | 040 | `make lint test` |
| `feature/042-recall-demo` | Compare retrieval and abstention in a portable Meta replay | 041 | `make lint test` |
