# Common Ground

Explore a repeated prisoner's dilemma with 12 fictional agents. Select an
agent to compare the same encounter under four information policies. Try
Gus in round 19 of seed 42, then switch between No memory and Shared.

## Run locally

In the Cortex Nix shell with web dependencies installed, run `make society`.
Open `evidence-private/society.html` in a browser. It works offline and
includes the first seed's replay and summaries of both batches. The
simulator reads no forum data in this mode. Regenerating the local page
replaces any previous HTML export, leaving the forum JSON untouched.

To vary the starting seed, number of matches per agent or batch size, use
the Rust binary directly. It emits JSON to stdout.

    target/debug/cortex-society --seed 42 --rounds 24 --runs 200

The first seed supplies the replay. Every seed contributes to the batch
summary. Rounds range from 2 to 40 and runs from 2 to 1,000. Seeds advance
by one per run with 32-bit wraparound. With `--stream`, each round of the
first seed is emitted as a separate JSON line before the final JSON report.

## Run against disposable headless Discourse

Use the existing disposable site setup on port 4591. Run one experiment
at a time because the fixture shares a site configuration file. Do not
point the writer at a production category.

    export CORTEX_DISPOSABLE_ORIGIN=http://127.0.0.1:4591
    make society-live

Visit http://127.0.0.1:4597/ once the runner announces the address. It
creates a fresh restricted category and starts the experiment. Each new
round appears after the forum confirms it. The results table appears
after a second, read-only reconstruction. The server stays up for replay
until Ctrl-C. Reloading the page never starts another experiment. The
loopback server serves only the viewer and synthetic results. Other users
on the same machine can read them. The page polls once per second during
the run. To save a portable copy after completion, run
`node web/society/build.mjs` from the project root.

For the same forum experiment without a server, run `make society-forum`.
Both forum commands write 24 topics each time. The Rust writer uses the
configured editor account. There are no separate accounts for agents.
Each topic records a seed, round, six pairs and four ordered strings of
moves. IDs in the topic are one-based in the displayed name order starting
with Ash and moving clockwise. A fresh authenticated read must resolve to
the expected moves before those moves enter agent histories. Missing or
changed data aborts the experiment. The runner checks the complete export
against a read-only replay using the recorded topic IDs. Partial runs
leave the topics already written. The 50-topic memory scan limit applies.

The forum holds the first seed of the 200-seed batch. The remaining 199
and a disjoint 1,000-seed replication run locally with the same rules.
Discourse stores the verified history. Rust enforces which observations
agents may use. No posts from human participants enter the simulation.

## Rules

Each round randomly pairs all agents without replacement. Two always
cooperate, two always defect, and eight are adaptive. All decisions use
prior rounds only. SplitMix64 supplies a Fisher-Yates shuffle and one draw
per player. For each seed, all four conditions share the same pairings
and draws. Actions and downstream observations can diverge.

| My choice | Other cooperates | Other defects |
| --- | ---: | ---: |
| Cooperate | 3 | 0 |
| Defect | 5 | 1 |

An adaptive player cooperates when its uniform draw is below
`(1 + weighted cooperative acts) / (2 + weighted meetings)` for this
partner. The starting probability is 0.5. No memory gives all reports
weight zero. Individual uses only the player's observations. Shared gives
all first-hand observations equal weight. Cortex starts with weight one
on the player. It calls the existing two-hop activation routine, passing
40% of the weight at each hop along directed edges from observer to
partner, proportional to the number of cooperative acts received. An
observer's weight is the sum of its initial and incoming weights. No
outgoing cooperation means no propagation. Weights are not normalized
again, so information volume and the influence of the prior can differ
between modes. Payoffs have no effect on future choices.

## Interpretation

The table averages one value per simulated society. Cooperation is the
fraction of actions that cooperate. Points per turn averages player
payoffs. Gini measures final score inequality. Repeat pairs met at least
twice and mutually cooperated on every encounter. The first defection
permanently disqualifies that pair. These ties do not affect future
matching. Round swing is the mean absolute change in cooperation from
one round to the next. Uncertainty is 1.96 times the standard error of
within-seed cooperation differences relative to No memory. It describes
simulation variability, with no adjustment for multiple comparisons.

These are consequences of a chosen policy and a fixed population. No
strategies evolve. There is no resource pool, bargaining, deliberate
coalition formation, or language model deciding how agents behave.
