# Manual refresh regression

Code inspection identified the mismatch between manual refresh and focus.
The selected behavior is to repeat the last submitted search and preserve
pending input. A scoped review of the fix included the HEAD viewer page
and the committed Cortex refresh and Commons delivery tests. Particle-1
returned the plan saved in tests/refresh-plan.json through Claux. The
generator checked its quote against the added lines.

Both a direct Chromium comparison and `make compare-refresh` observed
the following on the disposable headless fixture.

| Page | Request after editing the draft and clicking Refresh | Results |
| --- | --- | --- |
| 5580864 | /graph | 0 |
| Patched | /search with Zephyr | 3 matching independent reads |

The patched input retained the unsubmitted draft. The standard viewer
browser test also passed its origin, token, keyboard, citation and access
revocation checks. The revoked search now reports no matching memories.
The build emitted deprecation warnings in generated SvelteKit code.

`make lint test` passed with 33 Rust tests, one separate MCP integration
ignored, and five Python checks. No review vote was created. The comparison
establishes the behavior difference, not which reference inspired the model.
