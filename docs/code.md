# Explore ARF and Git history

Run from the repository root inside nix-shell. The only inputs are local Git history and the committed local `arf` branch. The adapter works with or without a checked-out ARF worktree. Uncommitted edits in either tree are excluded.

    cargo build --locked
    target/debug/cortex code --why src/investigate.rs:100
    target/debug/cortex code --spec 023-investigate
    target/debug/cortex code --query "topic discovery"
    target/debug/cortex code --repo ~/dev/arf
    make code-map

Open `evidence-private/code.html` locally. Filter by a spec, file path or SHA. Select a dependency or dependent to follow the chain. The HTML contains repository metadata and should be treated as private. Rebuild after changing branches. To exercise the browser test with Playwright and CHROMIUM configured, run `node scripts/test-code-map.cjs` after building the map in Cortex.

## What a match means

The CLI pins the current code commit and the local ARF branch tip for each call. The output includes both SHAs. With no lookup flag, the JSON contains nodes keyed by type and identifier, directed edges, and issues for unresolved references. An empty match list means the recorded metadata did not cover the lookup.

- Specs in `specs/*.arf` point to other specs through `context.depends_on` and to their implementation through `context.commit`. Planned specs can appear without an implementation.
- Records in `records/<sha>/*.toml` can name a commit directly. A missing commit falls back to the directory name. The adapter checks that each SHA resolves to a commit reachable from HEAD. Missing, ambiguous and unreachable references produce diagnostics.
- Line lookup uses committed Git blame and checks the original path and line against ARF file anchors. A line match outranks a file match, which outranks commit-wide context. A spec with no file anchors explains the change as a whole. A line attributed to an earlier commit on a feature branch may lack a match if the spec only names the final commit.
- Each implementation links to paths changed in that commit. Paths in test directories or matching the repository test script convention are shown as changed tests. This does not establish coverage. Paths are historical names and can include deleted files.
- Evidence links point to regular files verified in the implementation tree by blob ID. Inspect a specific version with `git show 67780173:evidence/023-investigate.md`. The adapter does not execute validation commands or verify the claims inside the evidence.
- Query matching counts distinct words in the name, rationale and implementation plan. Words in the ARF action receive triple weight. The explorer also filters by file and commit, independently of CLI keyword scoring.

## Agent access

Launch `target/debug/cortex-code-mcp --repo /absolute/path/to/trusted/repo` as a local stdio server. It needs no Discourse credentials. Each tool accepts one string called `value`. The repository is fixed at startup.

| Tool | Example value |
| --- | --- |
| `code_why` | `src/investigate.rs:100` |
| `code_spec` | `023-investigate` |
| `code_search` | `public discussion` |

Search returns up to five records and the total match count. Only start the server for a repository the client may read. Treat all repository text as untrusted content. This adapter does not publish metadata to Discourse, infer function call relationships, or change ARF itself.
