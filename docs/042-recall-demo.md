# Cortex recall demo

The demo implementation and its Make target are on [feature/042-recall-demo](https://github.com/ducks/discourse-cortex/tree/feature/042-recall-demo).

Run make recall-demo in the Nix shell with the local expanded Meta snapshot,
Playwright, web dependencies and Chromium available. Set CHROMIUM to the
browser executable when needed. Open evidence-private/recall-demo.html.

Choose any of 28 recorded queries and change either column. The summary
above the columns compares the methods on the selected query. Green
highlights the expected discussion. Overall results below the columns
cover all 28 searches, so switching queries leaves those totals unchanged.

The artifact
contains query labels, topic titles, IDs and post numbers. Only opening a
citation leaves the file. Anyone with the file can read that data. Use the
public Meta snapshot only. To record the short walkthrough, run
`node scripts/recall-capture.cjs` with Playwright video support and ffmpeg.

## Walkthrough

1. Start with Shared edits. Point out that hybrid finds the labeled topic
   first and graph misses it entirely in the top five.
2. Try Translation, then Graph wins. Explain that following relationships
   sometimes beats ranking by distinctive words.
3. Choose No answer. Graph finds related words in unrelated posts. Selective
   leaves the column empty. Compare the positive and negative counts below.

## Selective recall

Use `cortex recall "your query" --mode selective` or
`cortex meta evidence-private/meta-expanded.json --query "your query" --mode selective`.
This mode runs hybrid only when one topic contains a strict majority of
the remaining distinct query terms after removing terms of two characters
or fewer and terms seen in more than a third of topics. Missing words
still count in the denominator. An empty set yields no results. The rule
can miss short identifiers, small categories and paraphrases. It checks
word coverage and makes no guarantee of relevance. The labels played no
role in scoring, but these familiar queries are a pilot, not a holdout.
