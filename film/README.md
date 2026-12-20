# Discourse Cortex short film

A 43-second, 1920 × 1080, 30 fps short with an original instrumental score. The video uses two real MCP recall sessions on a private, synthetic Discourse site. All dialogue is demonstration data.

## How it was made

- Seed 32 operations topics and 53 directed associations. A visitor asks whether the migration is complete.
- Start a new Cortex MCP subprocess in an empty directory. Ask "Where does Zephyr run?" with graph recall and explanations enabled. Save the returned citations, request paths and visible graph for the renderer.
- Sign in as the editor and capture them posting a trusted correction through the headless starter. The login itself never appears in the video. A presentation stylesheet enlarges type, gives test users initial avatars, adds an infrastructure breadcrumb and hides machine metadata on published posts. The edit uses a real correction marker.
- The editor also reinforces the primary-region association once in a separate MCP call. The vote changes the score split between primary and recovery. The correction changes the cited answer. These are independent operations. The film focuses on the correction.
- Start a fresh reader process. No previous chat, snapshot or index is supplied to it. Check that the result for the location has zero lexical matches and the citation now says Oslo.
- Render the captured graph and excerpts using the same Three.js projection and canvas renderer as the viewer. The film fixes the layout, camera, focus on the primary region, colors, timing, cursor and text reveals for readability. The result card extracts a city from the real returned post. No language model or trained neural network was used. Session timing is compressed. Browser shots are composed from the actual states of the themed page.

## Rebuild

Use the disposable site in ../docs/demo.md. The viewer must have its web dependencies installed. Run from the repo root with CHROMIUM pointing to Chromium, FFmpeg with libx264 and ffprobe on PATH, and the same CORTEX_DISPOSABLE_ORIGIN as the integration tests. The first four film commands mutate or read an isolated forum. The renderer and audio export are offline.

    npm ci
    npm ci --prefix web
    cargo build --locked
    bash film/provision.sh
    python3 film/sessions.py before
    node film/forum.cjs --submit
    python3 film/sessions.py after
    node film/render.cjs
    node film/render.cjs --render
    bash film/export.sh

Provision once per fresh story. The order of seeded topics is the layout order. Captures, credentials and the master MP4 are excluded from git. Run make test-viewer after provisioning and capturing the story. This test temporarily revokes and restores the synthetic reader's group membership. Run it separately from other live tests.

For an offline rebuild from the recorded test run, install the root and web npm dependencies, set CHROMIUM, and run the following from the repository root. The replay directory contains the five sanitized inputs.

    node film/render.cjs --replay --render
    bash film/export.sh
