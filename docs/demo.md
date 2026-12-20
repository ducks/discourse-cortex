# Proving the first eight tasks

Use a disposable forum and synthetic data. Keep the same site, category and topic IDs throughout. Do not run a seed script against a working community. The following commands describe the implementation target.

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
