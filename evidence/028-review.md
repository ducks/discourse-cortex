# Comparing the committed tests

The default lookup returned Commons and llm-mux. Only Commons supplied an
implementation revision. The comparison used the two selected test files,
without the shared terms, earlier diagnosis or a suggested scenario.

Particle-1 identified process failure between commit and notification.
Cortex b1d56e2 scripts/test-refresh.cjs line 46 puts the browser offline.
Commons 4a02629 tests/delivery.py line 173 kills the service. Lines 162-180
hold notifications, commit a message, restart and read from an earlier cursor.
Both quoted lines matched Git exactly.

The proposed test needs revision. Killing immediately after an edit races
the poll. Navigating to a fresh viewer clears the active query. The viewer
also differs from the Commons service because Discourse owns the write.
A narrower experiment would hold a changes response, edit the topic, drop
the response and verify that the same open page recovers the active search
and graph from authoritative reads. This tests missed delivery. Viewer
restart recovery is a separate question.

Offline verification after the default code demo uses
`python3 film/test_review.py`. The live comparison is optional.

## Live test

Added a second edit after the normal Helsinki to Oslo event. Playwright
intercepts the next changes request, commits the move to Bergen through
Rails, fetches the response, checks the change flag and aborts delivery.
The browser receives a connection reset. The test requires Bergen to appear
with Zephyr still in the input before another successful poll. It compares
the ordered excerpts and graph titles with independent CLI reads.

`make live-refresh` passed against the disposable headless instance. The
existing offline deletion, revocation and focus restoration checks passed
in the same run. No viewer code changed.

For a negative control, built an isolated copy of the Svelte viewer with
the call to load in the changes error handler replaced by a log statement.
The idle subscription and Oslo edit passed. Bergen timed out after ten
seconds and the trace ended at the event poll with no subsequent read.
