# Compare discovery rankings against fixed Meta topic labels

Measure keyword and graph search on 24 target queries and four absent cases. Save ranked topic and post IDs. Test preserving the first keyword hit and suppressing common-term-only matches in the evaluation harness. Leave live rankings unchanged pending independent validation.

make eval-meta, make lint and make test passed. Top-five retrieval rose from 19 to 20 of 24, while first-place hits fell from 13 to 12. The exploratory combined ranking recovered 13 first-place hits. The term check reduced absent-query hits from three to two of four. See docs/discovery.md and evidence/meta-rankings.tsv.
