# Discourse Cortex

A Rust client for a forum you can use as shared model memory. The first demo is a cold start. Save a decision, quit, correct it in Discourse, then ask a new process about the decision. It should quote the correction and link to the post. Wipe every Cortex file except its configuration and the answer should stay the same.

Planning repository. No service, credentials, model or live forum needed to inspect this plan. The application has yet to be built.

- [Implementation order](docs/plan.md) gives each branch, its prerequisite work and its test command.
- [Protocol](docs/protocol.md) defines what lives in the forum, how conflicts resolve and what reaches the model.
- [Demo and evaluation](docs/demo.md) describes the two-client experiment and learning criteria.
- [Acceptance cases](tests/cases.json) specify expected behavior for the implementation.

## Work from a spec

    export PATH="$HOME/.cargo/bin:$PATH"
    arf init
    arf spec list
    arf spec show 001-workspace
    nix-shell --run 'make test'

ARF stores the implementation tasks on the separate local arf branch mounted at .arf/. The index and scenarios live with the project. When transferring this repository, include both branches. The checker verifies the task graph and the index. It does not run future implementation tests.

Start each task from main using the branch in its context. Mark it in_progress in the ARF worktree. Run the validation command, capture sanitized evidence at the indicated path, record the implementation commit, then mark complete. Merge with --no-ff. Run make plan after changing task titles or dependencies.
