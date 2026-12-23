# Blend BM25, activation and personalized PageRank

Use cortex recall QUERY --mode hybrid --explain or cortex meta FILE --query QUERY --mode hybrid.
Hybrid uses BM25 on titles (weighted three times) and bodies, two-hop
activation and personalized PageRank with restart at lexical seeds.
Peak-normalized weights are 60%, 25% and 15%. No matching terms means
no results. Existing lexical and graph modes remain available.
Run make eval-meta eval-expanded to compare on the labeled snapshots.
