# Osmosis follow-up

[Osmosis ADR 0011](https://github.com/ducks/osmosis/blob/main/docs/adr/0011-storage-backends.md) requires per-call authorization, atomic mailbox submission, stable pagination and explicit capabilities. Cortex can provide human-editable project context today. Its forum scans cannot guarantee atomic claims, credential revocation across systems or idempotent submission under concurrency.

Start with an explicit publication interface in Osmosis. Have the operator bind one workspace to a private forum category. Publish only an approved decision summary, source reference and stable operation UUID. Save the resulting forum receipt in the authoritative Osmosis store. On an uncertain outcome reconcile against the existing receipt and visible marker before offering an explicit retry. Keep credentials, grants, approvals, artifacts, dispatch, acknowledgments and fencing in SQLite. Forum text never authorizes execution.

For reads, enforce the current workspace grant and recipient scope at the service boundary on every request. Use a forum principal scoped to that recipient and intersect both permissions before returning any title, text or reference. If those guarantees cannot be enforced, keep the adapter unavailable. Do not advertise mailbox operations through Store::from_backend until the corresponding contract tests pass.

For the first integration test, publish from one harness, correct the decision in Discourse, restart the recipient and verify it retrieves the new citation. Revoke each permission independently. Neither revocation may disclose the fact or title. Also test duplicate submission and a lost receipt. This is a design note only.

## Project updates in the current Osmosis tree

The [project update publisher](https://github.com/ducks/osmosis/blob/main/crates/bridge-store/src/project_updates.rs)
already gives us a place to start. A terminal task queues an update. The
publisher checks grants, delivers the message and commits its receipt in
one SQLite transaction. A Discourse HTTP request cannot join that transaction.

For a pilot, leave that path intact. Add an explicit operator action on
a published update to approve a redacted decision for a dedicated private
category. Store the approved body, update ID, route and operation UUID in
a separate durable outbox. Exclude native session IDs, artifact references
and prompts. Recheck grants and the intended audience before sending. Keep
the forum receipt separate from the existing mailbox status. A correction
can be a reply to the decision. Revoking an Osmosis grant cannot retract
copies already readable directly on the forum.

A full mailbox backend would need a server-side component to enforce
authorization, uniqueness, lineage and quotas atomically. A plugin could
implement those operations with its own database tables and expose just
those capabilities through StorageBackend. Test against ADR 0011 before
enabling any such operation. The existing headless topics and replies
are sufficient for the project memory pilot.
