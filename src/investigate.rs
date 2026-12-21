// Candidate generation uses the opening discussion. Review checks every captured reply.
use crate::{
    Error, Result,
    discovery::{Discussion, topic_id},
    html::paragraphs,
    rank::words,
};
use scraper::{Html, Selector};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use url::Url;

struct Document {
    topic: Discussion,
    terms: BTreeSet<String>,
    title: BTreeSet<String>,
    evidence: Vec<(String, BTreeSet<String>)>,
    references: BTreeSet<u64>,
}
impl Document {
    fn read(topic: Discussion, base: &Url, selector: &Selector) -> Result<Self> {
        let opener = topic.posts.first().ok_or(Error::Incomplete)?;
        if topic.id == 0 || opener.number != 1 || topic.posts.len() > 200 {
            return Err(Error::Incomplete);
        }
        let evidence: Vec<_> = paragraphs(&opener.cooked)
            .into_iter()
            .filter(|s| !s.starts_with("    "))
            .collect();
        let title = words(&topic.title);
        let mut terms = words(&evidence.join(" "));
        terms.extend(title.iter().cloned());
        terms.retain(|w| {
            w.chars().count() >= 4 && w.len() <= 48 && w.chars().all(char::is_alphabetic)
        });
        let mut references = BTreeSet::new();
        for post in &topic.posts {
            let doc = Html::parse_fragment(&post.cooked);
            for el in doc.select(selector) {
                for attr in ["href", "data-onebox-src"] {
                    if let Some(id) = el.attr(attr).and_then(|s| topic_id(base, s)) {
                        references.insert(id);
                    }
                }
                if let Some(id) = el.attr("data-topic").and_then(|s| s.parse().ok()) {
                    references.insert(id);
                }
            }
        }
        Ok(Self {
            topic,
            terms,
            title,
            evidence: evidence
                .into_iter()
                .map(|s| {
                    let terms = words(&s);
                    (s, terms)
                })
                .collect(),
            references,
        })
    }
    fn passage(&self, shared: &BTreeSet<String>) -> Option<&str> {
        let (count, s) = self
            .evidence
            .iter()
            .map(|(s, terms)| (terms.intersection(shared).count(), s))
            .max_by_key(|v| v.0)?;
        (count > 0).then_some(s)
    }
    fn cite(&self, passage: &str) -> Value {
        let link = |n: u64| format!("https://meta.discourse.org/t/-/{}/{n}", self.topic.id);
        let followup = self
            .topic
            .posts
            .iter()
            .skip(1)
            .filter_map(|p| {
                let text = paragraphs(&p.cooked).join(" ");
                if text.is_empty() {
                    return None;
                }
                Some((
                    (p.solved, p.user == self.topic.posts[0].user, p.number),
                    p,
                    text,
                ))
            })
            .max_by_key(|(key, _, _)| *key)
            .map(|(_, p, text)| {
                json!({
                    "url":link(p.number),"excerpt":crate::context::truncate(&text,450),
                    "accepted":p.solved,"authorReply":p.user==self.topic.posts[0].user
                })
            });
        json!({"id":self.topic.id,"title":self.topic.title,"url":link(1),"excerpt":crate::context::truncate(passage,600),"followup":followup})
    }
}
pub fn scan(mut topics: Vec<Discussion>) -> Result<Value> {
    topics.sort_by_key(|t| t.id);
    if topics.is_empty() || topics.len() > 250 || topics.windows(2).any(|t| t[0].id == t[1].id) {
        return Err(Error::Incomplete);
    }
    let base = Url::parse("https://meta.discourse.org/").unwrap();
    let selector = Selector::parse("[href],[data-topic],[data-onebox-src]").unwrap();
    let docs = topics
        .into_iter()
        .map(|t| Document::read(t, &base, &selector))
        .collect::<Result<Vec<_>>>()?;
    let mut df = BTreeMap::new();
    for d in &docs {
        for term in &d.terms {
            *df.entry(term).or_insert(0usize) += 1
        }
    }
    let n = docs.len();
    let weight = |d: &Document, w: &String| {
        ((n as f64 + 1.) / df[w] as f64).ln() * if d.title.contains(w) { 3. } else { 1. }
    };
    let norms: Vec<_> = docs
        .iter()
        .map(|d| {
            d.terms
                .iter()
                .map(|w| weight(d, w).powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .collect();
    let mut candidates = vec![];
    for (i, a) in docs.iter().enumerate() {
        for (j, b) in docs.iter().enumerate().skip(i + 1) {
            let shared: BTreeSet<_> = a
                .terms
                .intersection(&b.terms)
                .filter(|w| df[*w] <= (n / 8).max(2))
                .cloned()
                .collect();
            if shared.len() < 2 {
                continue;
            }
            let score = shared
                .iter()
                .map(|w| weight(a, w) * weight(b, w))
                .sum::<f64>()
                / (norms[i] * norms[j]);
            candidates.push((score, i, j, shared))
        }
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut rejected = BTreeMap::new();
    let mut drafts = vec![];
    let mut used = BTreeSet::new();
    for (score, i, j, shared) in &candidates {
        let (a, b) = (&docs[*i], &docs[*j]);
        let (x, y) = (&a.topic, &b.topic);
        let evidence = (a.passage(shared), b.passage(shared));
        let reason = if a.references.contains(&y.id) || b.references.contains(&x.id) {
            "already_referenced"
        } else if x.posts[0].user <= 0 || y.posts[0].user <= 0 || x.posts[0].user == y.posts[0].user
        {
            "same_or_unknown_author"
        } else if evidence.0.is_none() || evidence.1.is_none() {
            "missing_body_support"
        } else if shared
            .iter()
            .all(|w| !a.title.contains(w) && !b.title.contains(w))
        {
            "body_only"
        } else if used.contains(i) || used.contains(j) {
            "already_featured"
        } else if drafts.len() >= 10 {
            "below_cutoff"
        } else {
            let mut terms: Vec<_> = shared.iter().collect();
            terms.sort_by_key(|w| df[*w]);
            terms.truncate(8);
            used.extend([*i, *j]);
            let participants: BTreeSet<_> = x
                .posts
                .iter()
                .filter(|p| p.user > 0)
                .map(|p| p.user)
                .collect();
            let overlap = y.posts.iter().any(|p| participants.contains(&p.user));
            drafts.push(json!({
                "sources":[a.cite(evidence.0.unwrap()),b.cite(evidence.1.unwrap())],
                "terms":terms,"score":score,"sharedParticipant":overlap,
                "sharedTags":x.tags.intersection(&y.tags).collect::<Vec<_>>()
            }));
            continue;
        };
        *rejected.entry(reason).or_insert(0usize) += 1;
    }
    Ok(
        json!({"topics":n,"pairs":n*(n-1)/2,"candidates":candidates.len(),"excluded":rejected,"drafts":drafts}),
    )
}
