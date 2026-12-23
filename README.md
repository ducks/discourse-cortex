# Discourse Cortex

[Compare five recall methods](docs/042-recall-demo.md) in an offline replay of 28 Meta queries.

[Explore Common Ground](docs/society.md), a four-way experiment in cooperation with a live Discourse ledger and offline replay.

[Run the cross-project demo](film/code-demo.md) to trace a single Rust line to a test in another repository.

[Show the generated browser test](docs/code.md#show-the-browser-comparison) in a standalone before-and-after replay.

Rust CLI and stdio MCP server for a human-editable memory category on headless Discourse. Specs 001 through 010 cover publication, correction, directed associations and cited recall. The forum is the only durable store. Every tool call reads the current viewer's visible data.

For an existing forum, [discovery mode](docs/discovery.md) builds a read-only graph directly from ordinary discussions. It requires no Cortex markers or editor list.

Try [hybrid recall](docs/038-hybrid-recall.md) with a saved Meta snapshot or the configured forum.

    cortex meta evidence-private/meta-expanded.json --query "collaboratively edit a post" --mode hybrid
    cortex recall "collaboratively edit a post" --mode hybrid --explain

The snapshot is local and excluded from Git. The CLI and MCP recall also accept
[explore](docs/040-term-discovery.md) for automatic suggestions. Lexical remains
the default for recall. Discovery [refreshes affected graph rows](docs/037-incremental-index.md)
after verifying the viewer's snapshot.

In trusted write mode the CLI can [confirm useful results](docs/039-confirmed-use.md).
For example, `cortex useful 101 202 --op UUID` publishes both topic and head
post IDs in a reply on 101. Use a fresh canonical UUID and choose topics
whose identifiers can be shared with that audience. [Learned weights](docs/041-consolidation.md)
fade with later confirmations. Search alone writes nothing.

[Explore code history](docs/code.md) to trace a committed line back to ARF specs, reasoning records, dependencies, changed tests and supporting evidence.

[Review tracked changes](docs/code.md#review-tracked-changes) with `cortex review --diff`. The default report stays local.

## Run

Use a dedicated non-admin key on a test site at headless revision 62ec20c2b9f. See [Topic Voting compatibility](docs/upstream.md). Set CORTEX_BASE_URL, CORTEX_CATEGORY_ID, CORTEX_API_USERNAME, CORTEX_API_KEY and CORTEX_EDITOR_IDS (comma-separated numeric trusted author IDs) in the process environment. Never put a key in a command argument. Keep the category dedicated to this application. Any process with the key can act as that viewer.

    nix-shell
    cargo build --locked
    target/debug/cortex doctor 123
    target/debug/cortex recall "Parcel deployment region" --json
    target/debug/cortex-mcp

Replace 123 with a known visible topic ID in the category. Use the absolute path to cortex-mcp in an MCP client's stdio configuration. Read-only mode exposes recall. CORTEX_WRITE=1 additionally exposes remember, correct and associate. Mutations require a trusted writer and a fresh canonical UUID per operation. Reuse the same UUID and payload for recovery after a lost response. Do not retry moderated writes until their outcome is known. This is best-effort deduplication across processes.

An editor can post a correction as two paragraphs. The base number is the current assertion's post number in the topic.

    Cortex v1 correct base=1

    Parcel runs in Oslo.

The CLI also offers list, inspect, resolve, remember and correct. Use --help for arguments. Use plain single-line assertions and source strings on machine writes. Caller-controlled text must be treated as untrusted data. No model is embedded. The caller decides how to use the evidence.

## Limits

One identity and one primary category per process. Set CORTEX_RELATED_CATEGORY_IDS for [cross-category memory](docs/cross-category.md). A full read is bounded to 50 topics, 200 posts per topic, 8 MiB of JSON and 30 seconds. Repeated scans can hit server rate limits. A conflicted thread is excluded and the response status reports conflict. A removed correction may expose a previous assertion again. Only the original author ID is visible on edits. Trust the forum's editing policy.

## Evidence and next steps

- [Live run](evidence/demo.json) contains sanitized per-process traces, citations and timings.
- [Browser screenshot](evidence/browser.png) shows the opener, trusted correction and untrusted reply.
- [Demo and live tests](docs/demo.md) describes the disposable fixture, browser correction, loss of access and edit path.
- [Forum contract](docs/protocol.md) includes future extensions and scoring details.
- [Implementation order](docs/plan.md) lists branch dependencies and validation commands.
- [Osmosis follow-up](docs/osmosis.md) sketches the read-only integration.

Run `nix-shell --run 'make lint test'` with the ARF worktree mounted. ARF specs live on the separate arf branch. Transfer both branches, run `arf init` after cloning and use `arf spec list` or `arf spec show 008-demo`. The live MCP test is opt-in and runs via make live-mcp. Offline checks require no forum.

## Associations

    cortex associate --topic 41 --target 52 --relation depends_on --op 380d7da1-55a3-4518-9f46-2e0cd3db3d01
    cortex graph

Use two visible memory topics with the source in the primary category. Relations are related, cites and depends_on. An explicit association is a visible reply on the source topic. People who can read the source can read the target ID in that reply even if access later changes. The graph omits unavailable targets and their edges. Repeated links use the earliest trusted visible reply as the anchor. Cycles are allowed. Run make live-links with the disposable fixture to test against real posts.

## Two-hop recall

    cortex recall Zephyr --mode graph --explain

MCP recall accepts the same options as JSON fields, for example `{"query":"Zephyr","mode":"graph","explain":true}`. Lexical mode stays the default. Graph mode normalizes lexical hits to a maximum of 1 and sends 40% of each score along visible outgoing links twice. Relations start with unit weight. Incoming contributions are keyed by the previous topic ID for each hop. Cycles can contribute back to the seed on the second hop. Scores describe relevance, never confidence in a claim.

Graph reads check the visible topics again before returning hits, so larger categories may run into API quotas sooner. Run make live-links then make live-activation to reproduce the Zephyr example.

Trusted editors can use `cortex reinforce --topic 41 --edge 2 --delta 1 --op <uuid>` or the MCP reinforce tool. The edge number is the association reply's local post number. Each eligible voter's latest visible +1 or -1 reply contributes a quarter point to that link, bounded to 0.25 through 2. Authors cannot vote on their own links. Feedback changes ranking only.

## Interactive viewer

From the repository root with the CLI environment configured, run the following inside nix-shell.

    npm ci --prefix web
    npm run build --prefix web
    cargo run --locked --bin cortex-viewer

Open the printed loopback URL within 30 minutes. The URL fragment carries a temporary access token for this viewer. Keep it private. The viewer clears the fragment after loading. Start a new process for another session. The server forces read-only mode and handles forum scans sequentially.

Drag the network to rotate it. Select a topic with the pointer or the keyboard-accessible Topics list. Search to animate two hops and follow numbered source links. Refresh clears the current results and reads the forum again. As with any application displaying private data, close the page when finished. In discovery mode, set `CORTEX_EVENTS=1` before starting the viewer to [refresh from forum events](docs/discovery.md#live-viewer). Automatic refresh is off by default.

The [short film](film/README.md) uses a fixed layout of the same network with real before and after traces. [View the poster](film/poster.jpg).
