# Expand anonymous Meta snapshots and measure retrieval with competing topics

Support paginated seed feeds and resumable captures. Preserve the fixed pilot, raise the offline index cap to 250 while retaining the authenticated 50-topic limit, and add a neighborhood filter to the map.

make lint test eval-meta eval-expanded passed. Chromium verified navigation and filtering. Expanded capture fb95d23edc517eaac7269c686357f1283e2f8e5cf9298d441b81728eec3150e8 contains 150 unique topics, 1464 posts, 113 links, 29 quotes and 211 directed tag suggestions. Keyword, graph and keyword-first search found 15, 17 and 17 of the original 24 targets in the top five. First-place counts were 11, 10 and 11. All four absent questions returned irrelevant hits across modes. The original questions were reused, so these results measure competition on a larger snapshot and do not validate generalization.
