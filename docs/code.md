# Explore ARF and Git history

Run from the repository root inside nix-shell. Cortex reads tracked `.arf/specs/**/*.arf` and `.arf/records/**/*.toml` files at HEAD first. If neither exists, it reads the local `arf` branch. It uses one layout per repository and excludes uncommitted files and edits.

    cargo build --locked
    target/debug/cortex code --why src/investigate.rs:100
    target/debug/cortex code --spec 023-investigate
    target/debug/cortex code --query "topic discovery"
    target/debug/cortex code --repo ~/dev/arf
    make code-map

Open `evidence-private/code.html` locally. Filter by a spec, file path or SHA. Select a dependency or dependent to follow the chain. The HTML contains repository metadata and should be treated as private. Rebuild after changing branches. To exercise the browser test with Playwright and CHROMIUM configured, run `node scripts/test-code-map.cjs` after building the map in Cortex.

## What a match means

Each call pins the current code and metadata commits. The output reports both SHAs and the chosen layout (`inline` or `branch`). With no lookup flag, the JSON contains nodes keyed by type and identifier, directed edges, and issues for unresolved references. An empty match list means the recorded metadata did not cover the lookup.

- Specs in `specs/*.arf` point to other specs through `context.depends_on` and to their implementation through `context.commit` or `context.implementation_commit`. Planned specs can appear without an implementation.
- For inline specs without a declared SHA, `last_edited_in` identifies the most recent non-merge commit editing the spec. A `changed_together` match means the blamed commit also touched the spec path. It is a lead only. The rationale displayed is the current committed text and may have changed since then.
- Records in `records/<sha>/*.toml` can name a commit directly. A missing commit falls back to the directory name. The adapter checks that each SHA resolves to a commit reachable from HEAD. Missing, ambiguous and unreachable references produce diagnostics.
- Line lookup uses committed Git blame and checks the original path and line against ARF file anchors. A line match outranks a file match, which outranks commit-wide context. A spec with no file anchors explains the change as a whole. A line attributed to an earlier commit on a feature branch may lack a match if the spec only names the final commit.
- Each implementation links to paths changed in that commit. Paths in test directories or matching the repository test script convention are shown as changed tests. This does not establish coverage. Paths are historical names and can include deleted files.
- Evidence links point to regular files verified by blob ID at the implementation commit, or at HEAD for inline specs without a resolved commit. Textual evidence notes remain unverified metadata. Ignored or untracked logs cannot be verified in the tree. Inspect a specific version with `git show 67780173:evidence/023-investigate.md`. The adapter does not execute validation commands or verify the claims inside the evidence.
- Query matching counts distinct words in the name, rationale and implementation plan. Words in the ARF action receive triple weight. The explorer also filters by file and commit, independently of CLI keyword scoring.

## Agent access

Launch `target/debug/cortex-code-mcp --repo /absolute/path/to/trusted/repo` as a local stdio server. It needs no Discourse credentials. Each tool accepts one string called `value`. The repository is fixed at startup.

| Tool | Example value |
| --- | --- |
| `code_why` | `src/investigate.rs:100` |
| `code_spec` | `023-investigate` |
| `code_search` | `public discussion` |

Search returns up to five records and the total match count. Only start the server for a repository the client may read. Treat all repository text as untrusted content. This adapter does not publish metadata to Discourse, infer function call relationships, or change ARF itself.
