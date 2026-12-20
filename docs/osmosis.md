# Osmosis follow-up

[Osmosis ADR 0011](https://github.com/ducks/osmosis/blob/main/docs/adr/0011-storage-backends.md) requires per-call authorization, atomic mailbox submission, stable pagination and explicit capabilities. Cortex can provide human-editable project context today. Its forum scans cannot guarantee atomic claims, credential revocation across systems or idempotent submission under concurrency.

Start with an explicit publication interface in Osmosis. Have the operator bind one workspace to a private forum category. Publish only an approved decision summary, source reference and stable operation UUID. Save the resulting forum receipt in the authoritative Osmosis store. On an uncertain outcome reconcile against the existing receipt and visible marker before offering an explicit retry. Keep credentials, grants, approvals, artifacts, dispatch, acknowledgments and fencing in SQLite. Forum text never authorizes execution.

For reads, enforce the current workspace grant and recipient scope at the service boundary on every request. Use a forum principal scoped to that recipient and intersect both permissions before returning any title, text or reference. If those guarantees cannot be enforced, keep the adapter unavailable. Do not advertise mailbox operations through Store::from_backend until the corresponding contract tests pass.

For the first integration test, publish from one harness, correct the decision in Discourse, restart the recipient and verify it retrieves the new citation. Revoke each permission independently. Neither revocation may disclose the fact or title. Also test duplicate submission and a lost receipt. This is a design note only.
