// An inferred link is evidence of a relationship, never permission to change a fact.
use crate::{
    Error, Result,
    activation::{Mode, propagate},
    html,
    http::Forum,
    rank,
};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use url::Url;

#[derive(Deserialize, PartialEq, Clone)]
pub struct Discussion {
    pub id: u64,
    pub title: String,
    pub category: u64,
    pub tags: BTreeSet<String>,
    pub posts: Vec<Entry>,
}
#[derive(Deserialize, PartialEq, Clone)]
pub struct Entry {
    pub number: u64,
    pub user: i64,
    pub cooked: String,
    pub likes: u64,
    pub solved: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Connection {
    source: u64,
    target: u64,
    relation: &'static str,
    weight: f64,
    reasons: Vec<String>,
    post_number: Option<u64>,
}
#[derive(Default)]
struct Signals {
    users: BTreeSet<i64>,
    links: BTreeMap<u64, u64>,
    quotes: BTreeMap<u64, u64>,
}
pub(crate) fn topic_id(base: &Url, href: &str) -> Option<u64> {
    let url = base.join(href).ok()?;
    if base.origin() != url.origin() {
        return None;
    }
    let parts = url
        .path()
        .strip_prefix(base.path())?
        .strip_prefix("t/")?
        .trim_end_matches('/')
        .split('/')
        .collect::<Vec<_>>();
    let index = usize::from(parts.first()?.parse::<u64>().is_err());
    let n = parts.get(index)?.parse().ok()?;
    if parts.len() > index + 2
        || parts
            .get(index + 1)
            .is_some_and(|p| p.parse::<u64>().is_err())
    {
        return None;
    }
    Some(n)
}
fn extract(base: &Url, t: &Discussion) -> Signals {
    let mut s = Signals::default();
    let selector = Selector::parse("a[href],aside.quote[data-topic]").unwrap();
    for p in &t.posts {
        if p.user > 0 {
            s.users.insert(p.user);
        }
        let doc = Html::parse_fragment(&p.cooked);
        for el in doc.select(&selector) {
            if el
                .ancestors()
                .filter_map(scraper::ElementRef::wrap)
                .any(|e| matches!(e.value().name(), "blockquote" | "aside" | "code" | "pre"))
            {
                continue;
            }
            if let Some(id) = el.attr("href").and_then(|href| topic_id(base, href)) {
                s.links.entry(id).or_insert(p.number);
            }
            if let Some(id) = el.attr("data-topic").and_then(|v| v.parse().ok()) {
                s.quotes.entry(id).or_insert(p.number);
            }
        }
    }
    s
}
struct Indexed {
    document: crate::hybrid::Document,
    topic: Discussion,
    signals: Signals,
    title: BTreeSet<String>,
    bodies: Vec<String>,
    postings: BTreeMap<String, Vec<usize>>,
}
impl Indexed {
    fn new(base: &Url, topic: Discussion) -> Self {
        let signals = extract(base, &topic);
        let title = rank::words(&topic.title);
        let mut postings = BTreeMap::<String, Vec<usize>>::new();
        let bodies: Vec<String> = topic
            .posts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let body = html::paragraphs(&p.cooked).join("\n");
                for word in rank::words(&body) {
                    postings.entry(word).or_default().push(i);
                }
                body
            })
            .collect();
        Self {
            document: crate::hybrid::Document::new(&topic.title, bodies.iter()),
            topic,
            signals,
            title,
            bodies,
            postings,
        }
    }
    fn best(&self, terms: &BTreeSet<String>) -> Option<(usize, &Entry, &str)> {
        let mut scores = vec![0; self.bodies.len()];
        for term in terms {
            if let Some(posts) = self.postings.get(term) {
                for &i in posts {
                    scores[i] += 1
                }
            }
        }
        let (i, p) = self
            .topic
            .posts
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.bodies[*i].is_empty())
            .max_by_key(|(i, p)| {
                (
                    scores[*i],
                    p.solved,
                    p.likes.min(10),
                    std::cmp::Reverse(p.number),
                )
            })?;
        Some((
            scores[i] + 3 * self.title.intersection(terms).count(),
            p,
            &self.bodies[i],
        ))
    }
}
fn edges(topics: &BTreeMap<u64, Indexed>, dirty: &BTreeSet<u64>) -> Vec<Connection> {
    let mut edges = vec![];
    for Indexed {
        topic: a,
        signals: src,
        ..
    } in dirty.iter().map(|id| &topics[id])
    {
        let mut inferred = vec![];
        for Indexed {
            topic: b,
            signals: dst,
            ..
        } in topics.values()
        {
            if a.id == b.id {
                continue;
            }
            let quote = src.quotes.get(&b.id);
            let link = src.links.get(&b.id);
            let common = src.users.intersection(&dst.users).count();
            let tags: Vec<_> = a.tags.intersection(&b.tags).collect();
            let mut reasons = vec![];
            let (relation, mut weight, post) = if let Some(&n) = quote {
                reasons.push(format!("Quoted in post #{n}"));
                ("quotes", 1.5, Some(n))
            } else if let Some(&n) = link {
                reasons.push(format!("Linked in post #{n}"));
                ("links", 1., Some(n))
            } else if !tags.is_empty() {
                ("similar", 0., None)
            } else {
                continue;
            };
            if !tags.is_empty() {
                weight += 0.3 * tags.len().min(2) as f64;
                reasons.push(format!(
                    "Shared tags: {}",
                    tags.iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            }
            if common > 0 {
                weight += 0.08 * common.min(3) as f64;
                reasons.push(format!(
                    "{common} shared participant{}",
                    if common == 1 { "" } else { "s" }
                ))
            }
            if a.category == b.category {
                weight += 0.08;
                reasons.push("Same category".into())
            }
            let e = Connection {
                source: a.id,
                target: b.id,
                relation,
                weight: (weight * 100.).round() / 100.,
                reasons,
                post_number: post,
            };
            if post.is_some() {
                edges.push(e)
            } else {
                inferred.push(e)
            }
        }
        inferred.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.target.cmp(&b.target)));
        edges.extend(inferred.into_iter().take(3));
    }
    edges
}
type Search<'a> = (&'a str, Mode, usize, bool);
pub fn project(base: &Url, topics: Vec<Discussion>, search: Option<Search<'_>>) -> Result<Value> {
    let mut index = Index::new(base.clone());
    index.refresh(topics)?;
    index.read(search)
}

pub struct Index {
    base: Url,
    topics: BTreeMap<u64, Indexed>,
    links: Vec<Connection>,
}
impl Index {
    pub fn new(base: Url) -> Self {
        Self {
            base,
            topics: BTreeMap::new(),
            links: vec![],
        }
    }
    pub fn refresh(&mut self, mut topics: Vec<Discussion>) -> Result<usize> {
        topics.sort_by_key(|t| t.id);
        if topics.len() > 250
            || topics.windows(2).any(|pair| pair[0].id == pair[1].id)
            || topics
                .iter()
                .any(|t| t.id == 0 || t.posts.is_empty() || t.posts.len() > 200)
        {
            self.topics.clear();
            self.links.clear();
            return Err(Error::Incomplete);
        }
        let mut changed = BTreeSet::new();
        let mut tags = BTreeSet::new();
        for (&id, old) in &self.topics {
            if topics
                .binary_search_by_key(&id, |t| t.id)
                .ok()
                .is_none_or(|i| topics[i] != old.topic)
            {
                changed.insert(id);
                tags.extend(old.topic.tags.iter().cloned());
            }
        }
        self.topics
            .retain(|id, _| topics.binary_search_by_key(id, |t| t.id).is_ok());
        let mut rebuilt = 0;
        for t in topics {
            if self.topics.get(&t.id).is_some_and(|old| old.topic == t) {
                continue;
            }
            changed.insert(t.id);
            tags.extend(t.tags.iter().cloned());
            self.topics.insert(t.id, Indexed::new(&self.base, t));
            rebuilt += 1;
        }
        if !changed.is_empty() {
            let dirty: BTreeSet<_> = self
                .topics
                .iter()
                .filter_map(|(&id, t)| {
                    (changed.contains(&id)
                        || !tags.is_disjoint(&t.topic.tags)
                        || t.signals
                            .links
                            .keys()
                            .chain(t.signals.quotes.keys())
                            .any(|k| changed.contains(k)))
                    .then_some(id)
                })
                .collect();
            self.links
                .retain(|e| self.topics.contains_key(&e.source) && !dirty.contains(&e.source));
            self.links.extend(edges(&self.topics, &dirty));
            self.links.sort_by_key(|e| e.source);
        }
        Ok(rebuilt)
    }
    pub fn read(&self, search: Option<Search<'_>>) -> Result<Value> {
        let base = &self.base;
        let links = &self.links;
        let Some((query, mode, limit, explain)) = search else {
            return Ok(
                json!({"source":"inferred","nodes":self.topics.values().map(|v|&v.topic).map(|t|json!({"topicId":t.id,"title":t.title,"category":t.category,"tags":t.tags,"url":format!("{base}t/-/{}",t.id)})).collect::<Vec<_>>(),"edges":links}),
            );
        };
        let terms = rank::words(query);
        if terms.is_empty() || query.len() > 4096 || !(1..=10).contains(&limit) {
            return Err(Error::Invalid);
        }
        let mut scores = BTreeMap::new();
        let mut selected = BTreeMap::new();
        for (&id, t) in &self.topics {
            if let Some((score, p, body)) = t.best(&terms) {
                scores.insert(id, score);
                selected.insert(id, (p, body));
            }
        }
        let weighted: Vec<_> = links
            .iter()
            .map(|e| (e.source, e.target, e.weight))
            .collect();
        let mut hybrid = if matches!(mode, Mode::Hybrid | Mode::Explore | Mode::Selective) {
            crate::hybrid::rank(
                scores
                    .keys()
                    .map(|&id| (id, &self.topics[&id].document))
                    .collect(),
                &terms,
                &weighted,
                mode,
            )
        } else {
            BTreeMap::new()
        };
        let trace = if matches!(mode, Mode::Graph) {
            propagate(&scores, &weighted)
        } else {
            BTreeMap::new()
        };
        let mut results = vec![];
        for (id, lexical) in scores {
            let score = match mode {
                Mode::Graph => trace.get(&id).map_or(0., |a| a.total()),
                Mode::Hybrid | Mode::Explore | Mode::Selective => {
                    hybrid.get(&id).map_or(0., |a| a.0)
                }
                Mode::Lexical => lexical as f64,
            };
            if score <= 0. {
                continue;
            }
            let (p, body) = &selected[&id];
            let mut hit = json!({"topicId":id,"postNumber":p.number,"url":format!("{base}t/-/{id}/{}",p.number),"excerpt":body,"score":score,"accepted":p.solved,"likes":p.likes});
            if explain {
                hit["components"] = json!({"lexical":lexical});
                if matches!(mode, Mode::Graph) {
                    hit["components"]["activation"] = json!(trace[&id]);
                } else if let Some((_, components)) = hybrid.remove(&id) {
                    hit["components"] = components;
                }
            }
            results.push((score, hit))
        }
        results.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut truncated = results.len() > limit;
        let mut budget = 4096;
        let mut hits = vec![];
        for (_, mut hit) in results.into_iter().take(limit) {
            let body = hit["excerpt"].as_str().ok_or(Error::Incomplete)?;
            let excerpt = crate::context::truncate(body, 500.min(budget));
            truncated |= excerpt.len() != body.len();
            if excerpt.is_empty() {
                break;
            }
            budget -= excerpt.len();
            hit["excerpt"] = json!(excerpt);
            hits.push(hit)
        }
        Ok(json!({"source":"inferred","status":"ok","truncated":truncated,"hits":hits}))
    }
}

#[derive(Default)]
pub(crate) struct SessionIndex(Option<(u64, u64, Index)>);
impl SessionIndex {
    pub fn connect(&mut self, config: &crate::Config) -> Result<&Index> {
        let mut forum = Forum::connect(config.clone()).inspect_err(|_| self.0 = None)?;
        self.load(&mut forum)
    }
    pub(crate) fn load(&mut self, f: &mut Forum) -> Result<&Index> {
        let mut index = match self.0.take() {
            Some((viewer, category, index))
                if viewer == f.viewer && category == f.cfg.category && index.base == f.cfg.base =>
            {
                index
            }
            _ => Index::new(f.cfg.base.clone()),
        };
        index.refresh(f.verified_discussions()?)?;
        Ok(&self.0.insert((f.viewer, f.cfg.category, index)).2)
    }
}
impl Forum {
    pub fn discover(&mut self, search: Option<(&str, Mode, usize, bool)>) -> Result<Value> {
        SessionIndex::default().load(self)?.read(search)
    }
    fn verified_discussions(&mut self) -> Result<Vec<Discussion>> {
        let ids = self.ids(50)?;
        let mut snapshot = vec![];
        for id in &ids {
            snapshot.push(self.raw_topic(*id)?)
        }
        for t in &snapshot {
            if self.raw_topic(t.id)? != *t {
                return Err(Error::Changed);
            }
        }
        if self.ids(50)? != ids || self.identity()? != self.viewer {
            return Err(Error::Changed);
        }
        let topics = snapshot
            .into_iter()
            .map(|t| Discussion {
                id: t.id,
                title: t.title,
                category: self.cfg.category,
                tags: BTreeSet::new(),
                posts: t
                    .posts
                    .into_iter()
                    .map(|p| Entry {
                        number: p.post_number,
                        user: p.user_id,
                        cooked: p.cooked,
                        likes: p.like_count,
                        solved: false,
                    })
                    .collect(),
            })
            .collect();
        Ok(topics)
    }
}
