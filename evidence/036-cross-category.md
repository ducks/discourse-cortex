# 036 validation

Ran against the disposable headless Discourse instance on loopback port
4591. The source category admitted the writer and editor. Only the writer
could read the target category.

- Before association, graph recall for Zephyr returned just the launch
  decision. After a cites reply it also returned the Helsinki record with
  lexical score zero. Both graph nodes carried their origin category.
- Lexical recall for Helsinki found the target directly. Replaying the
  association returned the same receipt.
- With only the primary category configured, the writer saw one graph
  node and no edges. The editor saw the same graph with both categories
  configured and could neither recall Helsinki nor publish the link.
- The writer could not use a secondary source for a link, correction or
  feedback. The source reply still contains the numeric target ID.
- The feed test exercises a shared limit across categories, repeated
  summaries, mismatched categories and a topic appearing in two feeds.

Reproduce with make lint test and make live-cross after fixture setup.
