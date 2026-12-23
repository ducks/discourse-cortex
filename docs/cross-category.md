# Cross-category memory

A deployment decision in category 12 can cite an infrastructure record in
category 17. Use one viewer on one site and the same trusted editor list
for both categories. With the usual credentials and editor IDs set, run

    export CORTEX_CATEGORY_ID=12
    export CORTEX_RELATED_CATEGORY_IDS=17,23
    cortex graph
    CORTEX_WRITE=1 cortex associate --topic 101 --target 202 --relation cites --op "$(uuidgen | tr A-Z a-z)"
    cortex recall Zephyr --mode graph --explain

Replace the topic IDs with visible trusted memories. The source must be in
12. The target may be in any selected category. **The reply in 12 exposes
the numeric target ID to everyone who can read the source.** Only link
across audiences when sharing that identifier is acceptable.

Lexical recall searches all selected memories. Graph recall also follows
explicit directed associations, including between selected categories.
Graph nodes and hits include categoryId. Only visible trusted endpoints
contribute edges. An empty filtered feed contributes no topics. A denied
request aborts the operation. No additional category is inferred from a link.

Choose up to 15 distinct additional positive IDs. The combined scan still
allows 50 topics, including ordinary topics, and 200 posts per topic.
Each discussion must match its feed's category on read and verification.
The usual time and byte budgets still apply.

Writes including feedback stay in the primary category. Direct topic
inspection, list, doctor and correction use that category. To edit a
related memory, make its category primary. Discovery mode rejects the
additional IDs. Unset CORTEX_RELATED_CATEGORY_IDS for the original scope
and output format.

Run make live-cross with the [disposable site](demo.md) on port 4591.
The test creates two restricted categories and publishes synthetic memories.
