# Common Ground

The initial batch used seeds 42 through 241. After seeing a small change
in cooperation, we reran the same rules on seeds 10000 through 10999.
Each seed played 24 rounds under all four information policies.

| Mode | Cooperation, first | Cooperation, replication | Repeat pairs, first | Repeat pairs, replication | Replication Gini | Replication payoff |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| No memory | 50.31% | 50.01% | 2.90 | 2.91 | 0.156 | 2.26 |
| Individual | 50.23% | 50.05% | 4.83 | 4.82 | 0.114 | 2.23 |
| Shared | 50.83% | 50.04% | 8.96 | 8.74 | 0.087 | 2.16 |
| Cortex graph | 50.59% | 50.30% | 5.48 | 5.36 | 0.103 | 2.22 |

Shared memory's difference from No memory was +0.52 percentage points
in the first batch and +0.03 in the replication. The replicated paired
95% interval is approximately -0.18 to +0.24 percentage points. The
larger differences in repeat pairs and inequality persisted. Shared
memory also had a lower average payoff. The graph condition's replicated
difference was +0.29 percentage points with a margin of 0.12.

In round 19, seed 42, Gus met Ash. A draw of 0.605 produced defection
under No memory (0.5), and cooperation under Individual (0.875),
Shared (0.95) and Cortex (0.883).

The first forum run wrote disposable topics 226 through 249. The live
test wrote 251 through 274 in a separate restricted category. Each run
read back the first seed and verified a second reconstruction. The final
forum report matched a local run after excluding topic IDs. The Rails
fixture logged a thread allocation warning on a category query during
setup. Both runs completed.

`make lint test` passed with 36 Rust tests, five Python checks and the
separate MCP integration ignored. Built both local and forum exports.
Chromium verified offline desktop and mobile interactions, switching
batches and policies, playback and agent selection. The live browser
test followed new rounds through to the verified results table.
