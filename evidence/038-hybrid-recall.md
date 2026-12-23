# Blend BM25, activation and personalized PageRank

make lint test eval-meta eval-expanded passed. On 36 topics the top-five totals were 19 lexical, 20 graph and 21 hybrid. On 150 topics they were 15, 17 and 20 respectively. Hybrid MRR@5 was 0.6368 on the expanded snapshot versus 0.5292 graph. All three returned hits on all four absent queries there. Both snapshots share the same 24 positive labels. This pilot measures the blend as a whole.
