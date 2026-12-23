# Explore ARF and Git history

Run from the repository root inside nix-shell. Cortex reads tracked `.arf/specs/**/*.arf` and `.arf/records/**/*.toml` files at HEAD first. If neither exists, it reads the local `arf` branch. It uses one layout per repository and excludes uncommitted files and edits.

    cargo build --locked
    target/debug/cortex code --why src/investigate.rs:100
    target/debug/cortex code --spec 023-investigate
    target/debug/cortex code --query "topic discovery"
    target/debug/cortex code --repo ~/dev/arf
    make code-map

Open `evidence-private/code.html` locally. Filter by a spec, file path or SHA. Select a dependency or dependent to follow the chain. The HTML contains repository metadata and should be treated as private. Rebuild after changing branches. To exercise the browser test with Playwright and CHROMIUM configured, run `node scripts/test-code-map.cjs` after building the map in Cortex.

## What a match means

Each call pins the current code and metadata commits. The output reports both SHAs and the chosen layout (`inline` or `branch`). With no lookup flag, the JSON contains nodes keyed by type and identifier, directed edges, and issues for unresolved references. An empty match list means the recorded metadata did not cover the lookup.

- Specs in `specs/*.arf` point to other specs through `context.depends_on` and to their implementation through `context.commit` or `context.implementation_commit`. Planned specs can appear without an implementation.
- For inline specs without a declared SHA, `last_edited_in` identifies the most recent non-merge commit editing the spec. A `changed_together` match means the blamed commit also touched the spec path. It is a lead only. The rationale displayed is the current committed text and may have changed since then.
- Records in `records/<sha>/*.toml` can name a commit directly. A missing commit falls back to the directory name. The adapter checks that each SHA resolves to a commit reachable from HEAD. Missing, ambiguous and unreachable references produce diagnostics.
- Line lookup uses committed Git blame and checks the original path and line against ARF file anchors. A line match outranks a file match, which outranks commit-wide context. A spec with no file anchors explains the change as a whole. A line attributed to an earlier commit on a feature branch may lack a match if the spec only names the final commit.
- Each implementation links to paths changed in that commit. Paths in test directories or matching the repository test script convention are shown as changed tests. This does not establish coverage. Paths are historical names and can include deleted files.
- Evidence links point to regular files verified by blob ID at the implementation commit, or at HEAD for inline specs without a resolved commit. Textual evidence notes remain unverified metadata. Ignored or untracked logs cannot be verified in the tree. Inspect a specific version with `git show 67780173:evidence/023-investigate.md`. The adapter does not execute validation commands or verify the claims inside the evidence.
- Query matching counts distinct words in the name, rationale and implementation plan. Words in the ARF action receive triple weight. The explorer also filters by file and commit, independently of CLI keyword scoring.

## Agent access

For a single project, launch `target/debug/cortex-code-mcp --repo /absolute/path/to/trusted/repo` as a local stdio server. It needs no Discourse credentials. Each tool accepts one string called `value`. The repository is fixed at startup.

| Tool | Example value |
| --- | --- |
| `code_why` | `src/investigate.rs:100` |
| `code_spec` | `023-investigate` |
| `code_search` | `public discussion` |

Search returns up to five records and the total match count. Only start the server for a repository the client may read. Treat all repository text as untrusted content. This adapter does not publish metadata to Discourse, infer function call relationships, or change ARF itself.

## Cross-project retrieval

Pass one `--repo` per trusted project to either binary. Project names come from the canonical directory names and must be unique. Each project must have committed ARF metadata. Only include projects the same reader may see. One combined result can disclose text and file paths from every configured repository.

    roots=(--repo . --repo ../commons --repo ../squeal --repo ../arf --repo ../llm-mux)
    target/debug/cortex code "${roots[@]}" --query "delivery positions"
    target/debug/cortex code "${roots[@]}" --why discourse-cortex/src/events.rs:90
    target/debug/cortex code "${roots[@]}" --spec commons/004-delivery
    target/debug/cortex code "${roots[@]}" --related discourse-cortex/016-refresh
    target/debug/cortex-code-mcp "${roots[@]}"

With multiple repositories, prefix file paths and spec IDs with the project name. Line and spec matches include `related` suggestions from other projects. The additional MCP tool `code_related` takes a `value` such as `discourse-cortex/016-refresh`. Keyword search ranks all projects together. Each request rebuilds the graph at the selected repositories' local revisions. Revisions are pinned separately for each repository. A failure reading any project fails the request.

To build a private, offline explorer with the same roots, run the following in Bash.

    mkdir -p evidence-private
    target/debug/cortex code "${roots[@]}" > evidence-private/workspace.json
    python3 scripts/code_map.py < evidence-private/workspace.json > evidence-private/workspace.html

Open the HTML, select **Show linked entries only**, then pick an entry and expand **Compare evidence**. Follow links in either direction. Each node ID has a repository prefix, including files or specs with identical local names.

### How suggestions work

Cortex compares the action, rationale and implementation plan in each pair of ARF entries across projects. It ignores short words, selected common words and words occurring in more than a tenth of entries, with a minimum frequency ceiling of two. A candidate needs four shared terms with at least one in both actions or rationales, or three with at least two there. Ranking favors rarer words and shorter descriptions. The top pairs receive an undirected `suggested` link, with at most three per entry. The link records the shared terms. Scores are ranking weights only.

This is a lexical heuristic over ARF text. It cannot establish a code dependency, verify that two bugs share a cause or guarantee that any link survives a change in the selected projects. Check the cited commits and tests before reusing a decision.

## Review tracked changes

From a trusted repository root with committed ARF metadata, run the built CLI.
The current repository is always included. Add a separate `--repo` for each
trusted peer. No Discourse credentials are required.

    target/debug/cortex review --diff
    target/debug/cortex review --diff --repo ../commons --path scripts/test-refresh.cjs

The JSON report compares HEAD to the tracked working tree, combining staged
and unstaged edits. Untracked files are excluded. Renames appear as removal
and addition. Replacements and deletions trace old lines through Git blame.
Insertions use the previous HEAD line, or the first line for a leading insert.
These matches carry `basis: adjacent`. New and formerly empty files have no
line history. A match shows one representative location per decision per file.
Only declared, reachable implementations qualify. Shared terms explain why
a peer appears. A peer without an implementation contributes no test text.

Review limits are 32 paths, 32,000 patch bytes and 512 old lines per file.
Use `--path` to narrow the diff. Binary and mode-only changes have no text
hunks. Cortex selects up to six historical regular test files, each up to
24,000 bytes and at most 48,000 bytes combined. Check the actual selection
in `tests`. Historical files can be stale.

### Optional Particle-1 review

    args=(review --diff --repo ../commons --path scripts/test-refresh.cjs --context web/src/routes/+page.svelte)
    target/debug/cortex "${args[@]}" --preview | jq -r .prompt
    target/debug/cortex "${args[@]}" --send | jq '{status, review}'

Preview the exact user prompt locally. Only use `--send` for content approved
for OpenRouter. Each invocation reads the repositories again. The prompt
includes zero-context text patches, selected historical tests and optionally
one regular file at HEAD from `--context` (up to 24,000 bytes). Check for
sensitive text, including removed lines. The runner needs Python 3, Claux
on PATH and configured OpenRouter credentials. It uses an isolated Claux
configuration and a denial gate for actions. Provider charges may apply.

A result of `abstained` means the model returned no finding. For an
`unverified_hypothesis`, the CLI checks a changed line and any structured
test quotation against the input. It returns the first exact matching location.
This does not verify prose, runtime behavior or the proposed fix. No proposed
test runs automatically. A clean selection returns `clean` without a model call.

## Save a review decision in Discourse

Save a report while the file has tracked changes. A model call is optional.
Use one operation UUID per decision and retain it for retries.

    mkdir -p evidence-private
    bin=target/debug/cortex
    "$bin" review --diff > evidence-private/review.json
    op=$(python3 -c 'import uuid; print(uuid.uuid4())')
    decision=(review-decision --report evidence-private/review.json
      --path scripts/test-refresh.cjs --verdict rejected
      --finding "Recovery requires another successful poll"
      --reason "The error handler reloads the active search directly."
      --op "$op")
    "$bin" "${decision[@]}"

The command prints a local draft. Use a trusted saved report and check the
project, path, base commit, verdict and text before publishing. The report
supplies only those first three fields. It is an ordinary editable file.
Neither the diff nor model output is copied automatically. Use `accepted`
or `rejected` and describe one finding in your own words.

Configure the [memory category and editor credentials](../README.md#run).
Publishing creates a topic visible to that category's readers. A repeated
operation with identical content reuses the visible published receipt.
Reusing it with changed content returns a conflict. Check queued submissions
before retrying.

    CORTEX_WRITE=1 "$bin" "${decision[@]}" --publish
    "$bin" review --diff --memory

The optional `decisions` array includes the original verdict and base commit,
the current trusted text and the URL of the post supplying it. Corrections
update the rationale. Record a new decision to change the verdict. Retrieval
matches the canonical repository directory name and exact changed path
across revisions. Use distinct directory names for unrelated projects in a
shared category. Renamed paths do not match automatically. The category scan
uses the existing 50-topic limit. Private notes stay outside the review
prompt, including when combined with `--send`. Decisions without a connection do not affect ranking.

For integration tests, use the disposable fixture only. After setup and
startup, run `CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591 make live-review_memory`.

### Rank precedents with review decisions

Use a report that includes peers. Inspect the pairs before deciding whether
one precedent helped with a particular finding.

    "$bin" review --diff --repo ../commons --memory > evidence-private/review.json
    jq '.related[] | {from, key, baseScore, feedback, score}' evidence-private/review.json

To give feedback on a pair, include both keys in the decision draft. Use
the exact values from the same related entry. The local key must match
the selected path. For example, if the report contains this pair, draft
a vote with the following command.

    "$bin" review-decision --report evidence-private/review.json \
      --path scripts/test-refresh.cjs --verdict accepted \
      --from discourse-cortex/spec:016-refresh --related commons/spec:004-delivery \
      --finding 'Exercise a missed notification after a committed edit' \
      --reason 'The Commons recovery test suggested dropping a response.' \
      --op "$(python3 -c 'import uuid; print(uuid.uuid4())')"

To publish, rerun with the UUID shown in the draft and `--publish` with
writes enabled. Leave both keys off for a note without a vote. Existing
file-only decisions remain neutral.

With `--memory`, Cortex considers visible decisions for the same project,
changed path and directed pair. When multiple changed paths match the
same pair, each trusted opener still contributes only the highest matching
topic ID. A corrected rationale keeps the original vote. Each acceptance
adds 0.25 to a multiplier starting at 1. Each rejection subtracts 0.25.
The multiplier stays between 0.25 and 2. Multiply `baseScore` by this
weight to obtain `score`. The accepted and rejected arrays contain topic
IDs that link to the report's decisions. Equal scores keep the original
order. Omitting `--memory` skips the forum and uses the base scores.

This reorders the existing lexical shortlist. It cannot introduce new
peers. Local implementation tests get the first slots, then peer tests
follow ranked order until the file or byte budget runs out. The selected
files and order can therefore change in a model request. Inspect
`--memory --preview` before using `--memory --send`. The prompt excludes
reviewer identities, decisions, votes, and rationales.

## Replay recovery against a deliberate regression

Use the disposable headless site, with its fixture already set up and running,
the root Playwright and web dependencies installed, CHROMIUM configured,
and a sibling Commons checkout. Run in the Cortex Nix shell. Avoid other
fixture runs at the same time because they share the disposable site state.

    export CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591
    make regression-loop

The harness clones local HEAD into a temporary directory. It changes one
Svelte error handler to reload the graph without the active query, then
asks the review CLI for precedents. This scenario expects 016-refresh and
the Commons 004-delivery implementation with its delivery test. A new
ranking or code change that invalidates those assumptions stops the replay.

Both builds run the same browser probe. It opens a search, confirms an
ordinary edit arrives, drops a real change response and inspects the next
read. Only a graph-only request with the designated exit code counts as
the expected failure. The original viewer must request the same search,
render the changed result, agree with fresh reads and resume live polling.
Timeouts, build failures and inconsistent observations stop the run.

After both observations the Make target creates a private disposable
category, publishes a synthetic acceptance, and checks its topic ID and
increased score on a fresh review of the mutation. Local artifacts are
under `evidence-private/regressions/<operation UUID>/`. The fixture creates
test topics on every run. To skip the acceptance and ranking check, build
the binaries and run `python3 scripts/regression.py` without `--record`.

This is a fixed scenario with a hand-authored test. It measures whether
the test detects an injected regression. It does not discover a production
bug, execute generated code, or train on a real team's decisions.

## Generate a viewer test from a review

`make compare-refresh` reruns the saved Particle-1 proposal in
`tests/refresh-plan.json` without calling OpenRouter. It needs the same
disposable site, CHROMIUM, installed dependencies and Nix shell as the
recovery replay above. It compares the viewer page at 5580864 with the
current page using the same temporary checkout, viewer binary and plan.
Only the Svelte page changes between builds. The runner requires a
graph-only request with zero results on the old page and a passing test
on the new page. A timeout or server error does not count as a difference.

For a **new, uncommitted** change to the same page, create a scoped report
and inspect what the generation step would send.

    mkdir -p evidence-private
    export CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591
    page=web/src/routes/+page.svelte
    report=evidence-private/viewer-review.json
    plan=evidence-private/viewer-proposal.json
    target/debug/cortex review --diff --repo ../commons --path "$page" --context "$page" --preview > "$report"
    python3 scripts/generate_probe.py "$report"

With permission to send the preview data to OpenRouter, run these commands
from a trusted checkout with Claux on PATH and credentials configured.

    python3 scripts/generate_probe.py "$report" --send > "$plan"
    python3 scripts/compare_probe.py "$plan"

The proposal contains one exact added line, a sequence of browser actions
and checks. It starts with a submitted search, can edit or clear the draft
and fires one or more refresh, focus or online events. The runner supplies
the actual input text, event handlers and assertions. Model output cannot
supply JavaScript, shell commands, URLs or fixture operations. The driver
always checks that pending edits survive. A proposal may abstain or fail
to distinguish the two builds. This comparison covers lost search results
only. It never publishes a vote for a peer merely because its test was
included in the prompt.

## Show the browser comparison

Open `evidence-private/review-demo.html` in a browser and choose **Replay
test**. The three steps show actual Chromium captures from the original
viewer and the fix. Use the arrow keys or select a step to pause there.
Select either capture to enlarge it. **View evidence** shows the code
change, why Commons appeared, the generated test and the expected excerpts.

The single HTML file works offline. It embeds the screenshots, a local
font, the plan and fixture observations. It includes project and test
names, short Git IDs, example content and disposable topic numbers.
Inspect it before sharing. Keep the full review, logs and site configuration
private.

To rebuild, use the disposable server and browser setup from the recovery
replay. In the Nix shell with CHROMIUM set, run the following command.

    CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591 make review-demo

The target builds 5580864 and then substitutes the viewer page from
6cd3dd0. It runs the saved plan, checks the specific results and tests
the exported UI in an offline browser at desktop and phone sizes. It
also saves `evidence-private/review-demo.png` and
`evidence-private/review-mobile.png`. No model call is required.
