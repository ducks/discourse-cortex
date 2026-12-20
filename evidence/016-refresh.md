# Refresh discovery searches from headless Discourse events

An open viewer previously required manual refresh. Add opt-in event checks using the first session and topic positions, with bounded batches and fresh authenticated reads on change, focus and reconnect. Keep explicit recall independent of event delivery.

make lint test and the viewer build passed. The live-refresh Chromium script verified an idle poll, a real edit delivered by event, an offline deletion, revocation and restoration on focus against fresh CLI reads. The viewer sent no forum POST requests except read-only event polls. Missing cursor and reconciliation tests passed. The browser stops polling when hidden or closed.
