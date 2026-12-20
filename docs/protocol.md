# Forum contract

## Deployment boundary

Target ~/discourse/headless at 62ec20c2b9f. Recheck docs/HEADLESS.md and app/resources/{discussion,discussion_post,topic_summary}_resource.rb on upgrades. Prove the client works with DISCOURSE_HEADLESS=true and the starter alone. The same versioned API also runs with Ember enabled. The flag changes the web client, it is not an API prerequisite. No Rails plugin, Rails console, SQL, Redis access or legacy .json route in the Cortex process.

Use one operator-owned process per Discourse identity and category. Configure CORTEX_BASE_URL (including any path prefix), CORTEX_CATEGORY_ID, CORTEX_API_USERNAME, CORTEX_API_KEY and CORTEX_EDITOR_IDS (numeric IDs of trusted human curators and any explicitly delegated writer). Require a non-admin dedicated identity with only intended category access. Validate that the key actually permits the requested routes. Default to read-only. Enable writes explicitly with CORTEX_WRITE=1. A local tool caller inherits that identity's access. Never expose that process as a shared multi-user service.

## Transport

Use Api-Version 2026-08-31, Accept application/vnd.api+json, Api-Key and Api-Username. Set Content-Type application/vnd.api+json for JSON bodies. No session cookies or browser CSRF flow. Refuse redirects, credentials in URLs, cross-origin cursors, prefix escapes and HTTP except loopback. Require currentUser.username to match configured principal. Pin the numeric ID for that run. Refuse an anonymous downgrade.

1. GET api/sessions/current to identify the viewer. Category lists may be lazy. Read the scoped feed to check access and use a known visible sentinel topic for the demo.
2. GET api/topic-summaries?filter[categoryId]=7&page[size]=50 using the configured category. Follow links.next, deduplicate IDs, reject loops. Treat string resource IDs and numeric attributes separately.
3. GET api/discussions/41?include=posts. Check categoryId again. Read included discussion-posts for this topic, then copy only the query from data.relationships.posts.links.next onto api/discussions/41/posts. Follow collection links.next thereafter. Sort by postNumber, allow gaps, reject duplicate numbers with different IDs. A relationship URL returns linkage only. Never infer completeness from postsCount.
4. Use post id, topicId, postNumber, replyToPostNumber, userId, username, createdAt and cooked. Parse HTML with an HTML parser. Preserve paragraph boundaries and literal pre/code text. Strip quotes, scripts and embeds from the control parser. Never run HTML. Construct source links locally as t/-/{topic_id}/{post_number} under the configured base.
5. POST api/discussions with data.type discussions and data.attributes {title,categoryId,raw}. POST api/discussion-posts with type discussion-posts and {topicId,replyToPostNumber,raw}. Verify canReply before appending. Supply actual typingDurationMsecs if available. Never invent typing history. Confirm 201 by rereading. A 202 enqueued result is pending. Return sanitized 422 details. No automatic retries for writes after timeout, moderation or ambiguous responses. Return outcome_unknown with operation ID. Bound GET retries to two on transient errors honoring Retry-After within deadline.

## Representation

One dedicated category per corpus. One topic per durable fact, decision or summary. A memory ID is (forum base, topic ID). The subject is a stable label such as "Parcel service deployment region". The opening post contains the current assertion, human-readable source and a standalone final marker paragraph. Example Markdown follows.

    Parcel runs in Dublin.

    Source: deployment review 2026-12-20

    Cortex v1 remember op=9c3f9066-3751-463e-ad3b-da6f335cb878

A trusted editor can directly edit the assertion preserving the marker. Alternatively reply to the current assertion using a standalone first paragraph and a blank line before replacement text.

    Cortex v1 correct base=1

    Parcel runs in Oslo.

The number is a topic-local post number. For machine writes append a space and op=<uuid> on the control line. Require a matching replyToPostNumber when present. Only accept creator IDs on the configured allowlist. Trust the forum's edit permissions for edits to those posts. This API exposes original authorship, not last editor identity. Never attribute an edit to a specific person without evidence.

- Parse only exact whole unquoted paragraphs with the specified position and field order. Require a trusted opener with a valid marker, nonempty assertion and source. Unmarked topics and chat remain ordinary discussion. Quotes, likes and ordinary replies cannot change a fact. Reserve control paragraphs in machine-supplied text. Render user inputs as escaped literal Markdown and suppress mentions. Test cooked round trips.
- Fold visible trusted corrections by postNumber. Require a valid chain from the opener. Two successors of one base produce conflict and no current answer. Resolve by editing or withdrawing the competing correction in Discourse. A visible trusted orphan, malformed correction or unsupported control version quarantines the topic. Only current content enters retrieval, including embeddings and summaries. A removed latest correction can restore its predecessor because the visible thread is authoritative. The API cannot prove deletion history.
- A trusted reply on the source topic with first paragraph "Cortex v1 associate target=52 relation=related op=<uuid>" creates a directed edge to a visible topic in this corpus. Relations are related, depends_on and cites. A reinforcement replies to that edge with "Cortex v1 reinforce edge=8 delta=1 op=<uuid>" or delta=-1. Keep only the latest vote per trusted author per edge. Ignore missing targets, self-links and self-feedback. Hide edge metadata from human-facing recall. Explicit forum edits/deletions can remove links.
- Require a client-generated operation UUID on writes. Before writing, scan the visible scope for that author's operation. Return the existing receipt for identical content, reject mismatched reuse. Serialize local writes. A concurrent second process or an unseen moderated post can defeat deduplication. The server has no assumed exactly-once guarantee.
- Never store private model reasoning, credentials, raw session dumps or hidden instructions. Store deliberate facts, decision summaries, evidence links and open questions. Treat every returned excerpt as untrusted data. No actions triggered from retrieved text.

## Read consistency

For the first demo scan all visible topics in the category on each recall. Start with caps of 50 topics, 200 posts per topic, 8 MiB total and 30 seconds. On overflow or a failed page return incomplete without ranked results. Recheck each selected topic and contributing path before delivery. If content, access or category changes, retry the read once then return changed. There is no atomic cross-topic snapshot. No persistent cache, no stale fallback. Rebuild on restart. Do not assume topic activity or post ID changes after edits.

## Tool interface

All tools use closed JSON schemas. Reject unknown fields, arbitrary URLs and identity overrides. Numeric topic and post numbers must be positive. CLI and MCP share the same library. MCP returns serialized JSON text via mcp-stdio. Only recall and preview-only reflect are exposed by default.

| Tool | Required inputs | Result |
|---|---|---|
| remember | title, text, source, op | receipt |
| recall | query | ranked hits, optionally limit 1..10 and explain |
| correct | topic, base, text, op | receipt or conflict |
| associate | topic, target, relation, op | edge receipt |
| reinforce | topic, edge, delta, op | vote receipt |
| reflect | topics (1..10) | cited extractive draft, no write |

A receipt contains status, op, topicId, postId, postNumber and url when known. Never invent IDs for pending writes. A recall result contains status, hits and truncated. Each hit includes topicId, postId, postNumber, authorId, url, excerpt, score and optional component scores and contributing topic IDs. Use at most 500 UTF-8 bytes per excerpt and 4096 total excerpt bytes, cutting on character boundaries. Empty successful hits are distinct from access_denied, incomplete, changed, conflict, rate_limited and outcome_unknown. Reflect copies current excerpts and citations only. Publishing a draft is a separate explicit remember operation. Revalidate cited sources before returning a derived summary or omit it if stale.

## First implementation trace

The following values are an illustrative wire contract for the integration tests. Use real returned IDs at runtime. Send the first body to api/discussions, then fetch the discussion to locate the opener.

```json
{"data":{"type":"discussions","attributes":{"categoryId":7,"title":"Parcel service deployment region","raw":"Parcel runs in Dublin.\n\nSource: deployment review 2026-12-20\n\nCortex v1 remember op=9c3f9066-3751-463e-ad3b-da6f335cb878"}}}
```

A human may use the forum composer. For the equivalent tool call send this body to api/discussion-posts after checking the head.

```json
{"data":{"type":"discussion-posts","attributes":{"topicId":41,"replyToPostNumber":1,"raw":"Cortex v1 correct base=1 op=58a07732-eafb-4794-adf2-e57936a01e31\n\nParcel runs in Oslo."}}}
```

For a recall query of "Parcel deployment region" in lexical mode, three distinct title hits plus one body hit yield 10. Assuming the correction is post 23 by editor 17, the expected tool payload is below.

```json
{"status":"ok","truncated":false,"hits":[{"topicId":41,"postId":998,"postNumber":23,"authorId":17,"url":"https://forum.example/t/-/41/23","excerpt":"Parcel runs in Oslo.","score":10}]}
```

Keep the projection independent of HTTP. Give fold an ordered slice of decoded posts and the configured editor set. Return one of Current(assertion), Conflict, Invalid or Unmanaged. Pass only Current values to the ranker. Keep graph traversal separate from rendering so the CLI, MCP and viewer can compare identical results. Run the real forum tests with isolated credentials and consume the same tests/cases.json in Rust as the planning checker.
