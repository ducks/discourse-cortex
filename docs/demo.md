# Proving the first eight tasks

## Running the demo

The test harness assumes the local dv container named headless. It uses a separate checkout at /tmp/cortex-site with the pinned headless revision, database cortex_disposable and Redis DB 12. The DB and Redis index must be disposable and distinct from the development site. Fixture commands copy scripts into the container. Never expose fixture listeners publicly. The script provisions synthetic users, a private category, and site-specific API keys stored under evidence-private/ and in the disposable container. It disables mail and Topic Voting. It raises the API quota for repeated integration scans. The forum remains responsible for all access checks.

For a new disposable instance, run the following once inside the container from its Discourse checkout. Use a fresh directory, empty Redis index and a database that does not already exist.

    git worktree add --detach /tmp/cortex-site 62ec20c2b9f
    cd /tmp/cortex-site
    pnpm install --frozen-lockfile
    createdb cortex_disposable
    DISCOURSE_DEV_DB=cortex_disposable DISCOURSE_HEADLESS=true DISCOURSE_REDIS_DB=12 DISCOURSE_MESSAGE_BUS_REDIS_DB=12 bin/rails db:migrate

On the host in the Cortex Nix shell, run npm ci, then bash scripts/fixture.sh setup and bash scripts/fixture.sh pages once. Start bash scripts/fixture.sh serve and bash scripts/fixture.sh ember in separate terminals. Expose each port (4591, 4592, 4593) to the same loopback port on the host. On a local Docker bridge, use the container IP as DV_IP and run the following for each port in a separate terminal.

    socat TCP-LISTEN:$PORT,bind=127.0.0.1,reuseaddr,fork TCP:$DV_IP:$PORT

Run the sequence below with CHROMIUM set to the executable path of an installed Chromium. Provision creates a new demo category and sentinel each time. The seed title includes the category ID to avoid duplicate-title rejection. An empty working directory and new MCP child are used for every call. The evidence files belong to the test harness. No previous answer, report or key file is passed as memory to the children.

    export CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591
    scripts/demo.sh provision
    scripts/demo.sh seed
    make demo-verify
    scripts/demo.sh report

For the earlier gates run make live-doctor live-reader live-remember live-corrections live-recall live-mcp sequentially. Avoid concurrent tests because the harness temporarily revokes writer access. If interrupted during revocation run bash scripts/fixture.sh restore. Rebuild the disposable corpus when repeated test data reaches 50 topics.

Cortex accesses only versioned routes. Playwright drives the stock headless starter as the editor and visitor, including its own login and posting requests. The separate edit fixture uses the editor's authenticated post update on the Ember-enabled Rails instance sharing the same database. It exercises an in-place change to Bergen and restores Oslo. This fixture never participates in Cortex retrieval. The recorded demonstration uses MCP tool results directly, without an LLM.

## Expected behavior
Use a disposable forum and synthetic data. Keep the same site, category and topic IDs throughout. Do not run a seed script against a working community.

1. Provision a headless test forum with a restricted category and a sentinel. Create a writer, a human editor and an outsider. Grant writer and editor category access. Put their numeric IDs in the trusted list. Confirm the outsider cannot see the sentinel. Use a fresh test category or a fresh UUID for each run.
2. Run `cortex doctor`. Log viewer ID, version, origin and permitted test category. Capture a baseline `cortex recall "Parcel deployment region" --json` returning empty hits. Reject a missing sentinel separately.
3. Start `cortex-mcp` with writes enabled. Call remember using the Parcel example in protocol.md. Save its receipt, open the link in the forum, then stop the process. Launch a clean reader process with writes disabled. Ask where Parcel runs. Check the returned excerpt contains Dublin and cites post 1. Stop it.
4. Sign in through the forum starter as the trusted editor. Reply to the topic with the two paragraphs below. Keep the blank line. Wait for a published reply. Record its real post number.

       Cortex v1 correct base=1

       Parcel runs in Oslo.

5. Start a new MCP reader with an empty working directory and no saved conversation. Call recall with the original query. Require Oslo, the reply's post ID and its numbered URL. Fail if Dublin appears in the retrieved excerpts. Verify the tool result independently of any model's prose. When demonstrating with a model ask "Where does Parcel run? Cite the forum post." Record the answer and link.
6. Revoke the reader's access. Repeat the query, checking that no text, title, score or URL from the category is returned. Restore permissions. Run again with an untrusted reply claiming Paris. Oslo must remain current. Test the separate edit path with Ember enabled on the same backing forum if the starter lacks editing. Preserve the marker.
7. Record API method/path, redacted receipt, elapsed time and pass/fail per assertion. No keys, cookies, raw headers or real user data in evidence. The run fails if the client used a plugin route, direct database read, another storage service or a legacy API fallback.

## Evaluation after the demo

Measure on a fixed local deployment. Freeze labels, runtime versions, hardware and corpus digest. For each mode run one cold pass and five repeated passes. Split by subject, including exact terms, paraphrases, two-hop questions, ambiguous corrections and no-answer queries. Score recall@5 as the mean fraction of expected IDs found on answerable queries. Also report mean reciprocal rank and false hits on no-answer cases. For each expected hit verify the current post, not just the topic.

Proposed promotion threshold for a new default is at least five percentage points better recall@5 than the incumbent on held-out queries, no loss in reciprocal rank, zero forbidden content, no increase in no-answer false positives, and p95 below twice baseline within the read deadline. A small pilot only warrants a larger trial. Preserve the baseline switch. If the pilot has already informed tuning, collect a fresh held-out set before another decision.

A separate learning experiment needs independent labels. Start with a synthetic generator producing at least 200 training queries across 20 disjoint topic families. Fit on training families, tune on development only and open held-out labels once per frozen candidate. An unfavorable result still completes the experiment. The network viewer works with fixed propagation regardless of model quality.
