# Read committed ARF folders before falling back to the orphan branch

Squeal and Commons track specs directly in the code tree. Select the committed layout, read implementation_commit and evidence notes, resolve tracked evidence and label spec edits separately from declared implementations. Return changed_together for a blamed commit that edited an unbound spec.

make lint test passed with 26 tests and one ignored integration. Chromium verified Squeal, Commons and Cortex maps. Squeal yielded 122 specs and a co-change for src/server/protocol/extended.rs:113. Its 28 evidence references absent from HEAD remain diagnostics. Commons yielded 24 specs with 22 explicit implementation commits. Existing branch layouts still work.
