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

The Refresh button repeats the last submitted search and preserves unsubmitted edits in the input. Before the first search, it reloads the graph.

A visible tab also reconciles after about a minute without events. If event polling fails, the viewer requests a fresh snapshot and backs off event checks for one minute. Missing event metadata uses periodic refresh. A failed refresh clears displayed results. Search always rechecks the forum. Access changes may take until the next successful check or reconciliation to appear.

For the live Chromium test, use the disposable fixture, installed viewer dependencies and Playwright. Point `CHROMIUM` at the browser binary and set `CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591` before running `make live-refresh`.

## Meta search pilot

Run `make eval-meta` with the original `evidence-private/meta.json` capture. The runner checks the digest in `tests/meta-queries.json`. It writes each top-five topic and post ranking to `evidence-private/meta-report.json`. A new capture needs a new set of labels. The checked-in [rankings](../evidence/meta-rankings.tsv) contain numeric topic and post references only alongside the test queries.

I chose 24 queries with one intended topic each after inspecting the 36-topic sample. Eight use direct terms, eight paraphrase an intent and eight ask for a related resource. Four more have no intended answer in the sample. Labels were committed before running the comparison. This is a small exploratory test on a link-enriched sample. The intended topics reflect one judgment, and other answers may also be useful. The keyword baseline uses Cortex lexical scoring. Native Discourse search was outside this test.

| Ranking | First | Top five | Mean reciprocal rank at five | Opener in top five | Hits on absent questions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Keyword | 13/24 | 19/24 | 0.6417 | 18/24 | 3/4 |
| Graph | 12/24 | 20/24 | 0.6424 | 18/24 | 3/4 |
| Keyword first, graph for remaining slots | 13/24 | 20/24 | 0.6632 | 18/24 | 3/4 |
| Same with a term frequency check | 13/24 | 20/24 | 0.6632 | 18/24 | 2/4 |

The opener count measures which post was selected. A reply can be more useful than the opener. For example, the graph retrieved [the upgrade notification setting](https://meta.discourse.org/t/-/212994/2) at rank two when keyword search missed that topic entirely. The graph also pushed the target for the bundled plugins query from first to second and the small-screen pagination target from second to third.

The last two variants were added after inspecting the first results. The frequency check suppresses results unless at least one query term occurs in one to half of the topics. It eliminated the passport mismatch but still returned results for laptop battery replacement and phishing response. Only the evaluation example implements these variants. The top-five gain of 4.2 percentage points falls short of the proposed five-point threshold in [the demo plan](demo.md). Keep defaults unchanged and collect independent questions before drawing conclusions about ranking quality.

## Expanding a capture

Use a separate file to preserve the original pilot. The following commands assume the labeled 36-topic capture exists.

    cp -n evidence-private/meta.json evidence-private/meta-expanded.json
    python3 scripts/sample.py evidence-private/meta-expanded.json --resume --limit 150 --pages 3
    cargo build --locked
    target/debug/cortex meta evidence-private/meta-expanded.json | python3 scripts/map.py 414624 > evidence-private/meta-expanded.html
    make eval-expanded

The sampler checks up to five recent feed pages and follows links and quotes. It spaces requests by at least 1.1 seconds. It stops at the topic limit, after that many topic requests per invocation or when the queue is empty. It checkpoints after every accepted topic. Resume keeps existing entries as captured, including their old visibility and text. Keep these files private. Start from a new path to obtain a fresh anonymous capture.

The offline index accepts up to 250 topics. Authenticated scans still enforce 50. In the offline map, select **Neighbors only** to hide topics outside the current neighborhood. The expanded evaluation checks the original digest and requires an unchanged copy of every original topic at the start of the larger sample. It writes a separate report to `evidence-private/meta-expanded-report.json`. This tests competition from additional topics for the existing questions. Recheck the absent labels if new topics could answer them.

## Query-free investigations

Run `make investigate` against the expanded public snapshot. Open `evidence-private/digest.html` locally and expand each pair to inspect the cited opening posts and any selected replies. For another anonymous Meta capture use `target/debug/cortex meta FILE --investigate` and pipe the JSON through a local file to `python3 scripts/digest.py FILE.json`. This path reads no credentials and requires no running forum. The linked originals open on public Meta.

The scanner compares all unordered topic pairs. It counts alphabetic terms of at least four characters from titles and opening paragraphs, weights title terms threefold and downweights common words by inverse document frequency. The normalized similarity numerator requires at least two shared terms seen in at most one eighth of topics, with a floor of two topics. Scores measure textual overlap only.

Review filters exclude observed direct references in either direction, matching or unknown opening authors, missing paragraph support and matches with no shared term in either title. Each topic gets one slot at most in the ten highest remaining proposals. A follow-up favors an accepted answer, then the original author, then the latest readable reply. Topic links and participants are limited to captured posts. Absence of a link cannot establish that people missed a connection.

The JSON records exclusion counts and supporting excerpts. Treat them as untrusted data. The optional second argument to the renderer is a local JSON review with a SHA-256 digest of the exact report and notes keyed by ascending topic IDs joined with a hyphen. Each note contains an array of disposition, heading and rationale. Changed reports require fresh review. The scanner runs deterministic rules in one process. No agents are dispatched, no messages are sent and trusted memory is unchanged.
