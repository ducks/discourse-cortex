# Browser replay

Ran `make review-demo` with the disposable fixture. The original viewer
at 5580864 loaded the graph with zero results after manual refresh. The
page from 6cd3dd0 issued a search with Zephyr and returned three results.
The plan preserved the draft. Both builds ran the same Chromium driver.

The exported HTML passed offline desktop and mobile checks, including
automatic replay, manual steps, evidence and enlarged screenshots.
Visually checked the desktop and mobile captures. The standalone HTML
and PNG files remain under evidence-private. The SvelteKit build emitted
deprecation warnings in generated code. `make lint test` passed, with the
separate live MCP integration ignored.
