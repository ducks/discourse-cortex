# Review tracked changes

Replayed the scripts/test-refresh.cjs patch from 7f22d88 on its parent
eda75be in an isolated local clone. Added Commons, Squeal, ARF and llm-mux
as trusted peers. The insertion matched the adjacent HEAD line 45 at
b1d56e2 and selected 016-refresh. The historical test inputs were
scripts/test-refresh.cjs and Commons tests/delivery.py at 4a02629.

The first Particle-1 run cited an actual added assertion and line 24 of
the old browser test. It assumed a second successful changes poll would
deliver the edit. The error handler in web/src/routes/+page.svelte calls
load directly, so the proposed test would expect the wrong sequence.
Reject that finding. The CLI checks structured quotes and identifies
model output as a hypothesis.

Local validation includes cargo fmt, Clippy, the Rust suite, four offline
Python checks and a local CLI run against src/main.rs. The separate
disposable MCP integration is ignored by the Rust suite.

Repeating with --context web/src/routes/+page.svelte changed the proposal.
Particle suggested verifying a successful idle poll after recovery. The new
block alone does not assert that directly. The following offline scenario
already depends on a failed poll triggering Reconnecting. Treat this as a
possible improvement to test diagnostics, not evidence of a production bug.
Neither proposal was applied.
