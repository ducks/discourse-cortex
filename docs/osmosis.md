# Osmosis follow-up

[Osmosis storage contract](https://github.com/ducks/osmosis/blob/main/docs/adr/0011-storage-backends.md) and [backend overview](https://github.com/ducks/osmosis#storage-backends).

Start with a read-only project context adapter. Bind one Osmosis workspace to a private category and a dedicated Discourse principal. Use the existing Store::from_backend extension point only for operations whose complete authorization and persistence semantics can be met. Check the workspace grant first and intersect it with forum visibility. Return stable forum references and current excerpts. Keep unsupported capabilities absent from MCP and reject direct calls.

A useful first test is a handoff from one harness to another. Publish an explicitly selected decision to the forum, edit it there, restart the recipient and verify it reads the new version. Revoke each permission independently. Neither revocation may disclose the fact or title. Keep dispatch claims, grants, execution state and acknowledgments in SQLite. Forum replies have no atomic claim or guaranteed idempotency. A post can never grant execution.
