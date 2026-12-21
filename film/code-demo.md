# Where have we solved this before?

The 35-second film in `film/code-history.mp4` presents a recorded local lookup with animated typography and an instrumental score. It uses five explicitly configured Git repositories and one MCP call. The film is an edited replay. The terminal demo runs the lookup again.

## Live walkthrough

From the Cortex root in nix-shell, run `make code-demo`. The script expects sibling checkouts of discourse-cortex, squeal, commons, arf and llm-mux, each with committed ARF metadata. It starts the stdio server in an empty temporary directory with just PATH in its environment. Git history and the ARF records in those checkouts supply context. No prior conversation or language model is involved.

1. Open `src/events.rs` at line 90. Ask the audience what they would test if a reader lost access during a refresh.
2. Run the demo. Point out the only tool argument, `discourse-cortex/src/events.rs:90`. Let the audience read the project names and the raw request.
3. Show the blamed commit and the rationale in the linked ARF spec. Cortex proposes related records using shared terms. In the recorded run, Commons offered a concrete implementation and llm-mux returned a weaker match.
4. Show the separate Git inspection. The script lists changed test paths from each suggested implementation commit. Inspect the actual assertions in Commons with the command below.
5. Close with the proposed Cortex test. Pause a refresh, revoke access, resume the read and verify no private content is returned. The demo found an existing example. It did not run the Commons VM test or implement that new Cortex test.

    git -C ../commons show 4a02629adf:tests/delivery.py | sed -n '124,145p'

For an unscripted follow-up, ask someone to pick a different committed line. Run `python3 film/code-demo.py PROJECT/PATH:LINE`. The same script also works when no related specs are found. It saves the latest request, response and Git inspection in `evidence-private/code-demo.json`. Keep the full JSON private. The snapshot can include unrelated local repository metadata.

## Rebuild the clip

Use the root Playwright installation and the viewer fonts from web/node_modules. Set CHROMIUM to the local Chromium executable and put FFmpeg with libx264 and ffprobe on PATH. Run these commands at the repository root.

    make code-demo
    mkdir -p film/tmp
    node film/score.cjs
    node film/code-render.cjs
    node film/code-render.cjs --render
    ffprobe -v error -show_entries stream=codec_name,width,height,r_frame_rate,duration,nb_frames -of compact film/code-history.mp4

The renderer checks the expected request, selected matches, source signature and test assertions before presenting this specific story. Source code comes from the captured Git revisions. The second suggestion is paraphrased. Results may change as the projects evolve. The MP4 contains project names, rationale text, short commit IDs and code excerpts. Review them before sharing externally.

## Optional test comparison

After running the default `make code-demo`, preview the complete prompt locally
with `python3 film/code-review.py`. This experiment selects the Cortex and
Commons test paths explicitly. It requires the sibling Commons checkout and
the declared implementation commits. It omits the ARF explanations.

Only `python3 film/code-review.py --send` runs Claux with Particle-1 via
OpenRouter. This sends both complete test files and their Git identifiers
and can incur charges. Claux must be on PATH or built in ../claux/target/release
with OpenRouter credentials configured. The temporary configuration excludes
user MCP servers and plugins. The permission gate denies action requests.
Raw text goes to evidence-private/particle.txt. A successful comparison writes
evidence-private/particle.json after checking two exact line quotations.
Check the exit status before reading results because previous files can remain.
Read the surrounding code before acting on a proposal. Quotes establish what
the files say, without validating the model's interpretation.
