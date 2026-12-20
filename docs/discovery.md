# Discovery from existing conversations

A node is a visible topic. Each edge describes evidence that a reader might want to follow. The graph is rebuilt on request. There is no background worker, training pass or writeback.

## Headless site

Use the base URL, category ID, username and scoped API key from the README. Start with a small category. Discovery checks the same viewer and re-reads the topic contents and feed before returning. It rejects snapshots over 50 topics or 200 posts per topic. Keep curated mode for explicit corrections and trusted assertions.

    export CORTEX_DISCOVER=1 CORTEX_WRITE=0
    target/debug/cortex graph
    target/debug/cortex recall Zephyr --mode graph --explain

The same configuration works for the viewer and MCP recall. The default recall mode remains lexical. The pinned versioned API supplies post HTML, participants and likes. The current reader has no tags or accepted-answer data on that path.

## Public Meta experiment

Run from the project root in nix-shell with a built CLI. No key is needed. The sampler uses public Discourse JSON over HTTPS independently of the authenticated client.

    mkdir -p evidence-private
    python3 scripts/sample.py evidence-private/meta.json
    target/debug/cortex meta evidence-private/meta.json --query crawlers
    target/debug/cortex meta evidence-private/meta.json | python3 scripts/map.py > evidence-private/meta.html

Open the HTML locally. Select a topic to inspect incoming and outgoing links. Follow a source post to check the evidence. Toggle tag matches to see direct references alone. The map combines reciprocal suggestions and prioritizes direct references in the sidebar. Pass a numeric topic ID to map.py to set the initial selection.

By default the sampler starts with 12 recent unpinned topics and follows up to five referenced IDs per topic, with a budget of 36 topic requests. Supply numeric seed IDs after the file name to start elsewhere. Only the first response page of regular visible posts is sampled. This favors connected topics and misses later replies. The capture contains post bodies and author IDs. Keep it local. The HTML contains titles, URLs, tags and connection evidence. Both snapshots can become stale after edits, deletion or access changes.

## Evidence and scoring

- A cross-topic quote weighs 1.5 and a same-site topic link weighs 1. A quote takes priority when both point to the same topic. The source post number identifies the evidence.
- Each shared tag adds 0.3 up to 0.6. Keep up to three outgoing tag suggestions per topic. Each shared participant adds 0.08 up to 0.24. Matching categories add 0.08. Participants and categories alone never create edges.
- Search scores distinct matching words in the title and best matching post. Accepted answers and then likes break ties. Graph mode propagates 40% of activation per hop across outgoing edges in proportion to their weights for two hops. A lone tag edge can carry the whole outgoing share. Inspect the lexical score and incoming contributions before relying on a result.
- Treat excerpts as untrusted forum text. A reference can signal disagreement, and similar tags can connect unrelated discussions. No relationship establishes truth or indicates endorsement.

## Repeat searches

Long-running MCP and viewer processes keep an in-memory index per session in discovery mode. Each request verifies the current forum data. The viewer sends a single search request for both graph and hits so they use the same verified snapshot. The authenticated client still reads each visible topic twice to detect changes during the scan. This is the main cost on a remote site.

For each changed topic, Cortex extracts references and participants and builds a lookup from words to matching posts. Unchanged topics retain their parsed text and word lookups. Adding, updating or removing a topic recomputes the graph over all remaining topics because a change can affect other topics' top three suggestions. Removed topics leave the index. The session discards the index if a forum read fails or the site, viewer or category changes. There is no persistent cache. Separate CLI invocations start fresh.

Run the comparison on a saved anonymous snapshot with the following command.

    cargo run --locked --release --example index -- evidence-private/meta.json

The benchmark compares building an index for every query with refreshing and reusing one over the same 25 queries. It asserts equality of the complete results including scores and citations. Timings include snapshot comparison and graph scoring. They exclude file I/O, JSON decoding, HTTP and browser rendering. This measures Cortex processing cost only. Use `make live-index` on the disposable forum to compare a running viewer with fresh CLI reads after edits, deletion and permission changes.

## Live viewer

Build the viewer as described in the README and use the authenticated headless configuration.

    CORTEX_DISCOVER=1 CORTEX_EVENTS=1 CORTEX_WRITE=0 cargo run --locked --bin cortex-viewer

The visible tab checks for changes three seconds after the previous request completes. It stops checking while hidden and reads a fresh snapshot on focus or reconnect. An active search runs again on refresh. The CLI, MCP server and offline Meta map do not start a background poller.

The Rust viewer remembers the initial session channel positions and first topic positions for each verified snapshot. Each check verifies the viewer and sends up to 32 channels per read-only POST to `/api/event-polls`. The current 50-topic limit requires at most two poll requests per check. A retained event, cursor reset or lost subscription triggers a fresh read. The viewer never indexes message payloads. It uses the new positions only after the replacement snapshot is verified. Site-wide events can trigger extra scans even if the selected category is unchanged.

A visible tab also reconciles after about a minute without events. If event polling fails, the viewer requests a fresh snapshot and backs off event checks for one minute. Missing event metadata uses periodic refresh. A failed refresh clears displayed results. Search always rechecks the forum. Access changes may take until the next successful check or reconciliation to appear.

For the live Chromium test, use the disposable fixture, installed viewer dependencies and Playwright. Point `CHROMIUM` at the browser binary and set `CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591` before running `make live-refresh`.
