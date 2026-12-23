use crate::{
    Error, Result,
    activation::{Mode, propagate},
    discussion::Topic,
    fold::fold,
    http::Forum,
    rank,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
pub struct Candidate {
    pub topic: Topic,
    pub score: f64,
    pub components: Value,
    pub index: usize,
    pub text: String,
}
impl Forum {
    pub fn candidates(&mut self, query: &str, mode: Mode) -> Result<(Vec<Candidate>, bool)> {
        let terms = rank::words(query);
        if terms.is_empty() || query.len() > 4096 {
            return Err(Error::Invalid);
        }
        let network = self.network()?;
        let mut heads = BTreeMap::new();
        let mut scores = BTreeMap::new();
        let mut docs = BTreeMap::new();
        for (&id, t) in &network.nodes {
            let (p, text) = fold(t, &self.cfg.editors)?.ok_or(Error::Incomplete)?;
            let index = t
                .posts
                .iter()
                .position(|item| item.id == p.id)
                .ok_or(Error::Incomplete)?;
            if matches!(mode, Mode::Hybrid | Mode::Explore | Mode::Selective) {
                docs.insert(
                    id,
                    crate::hybrid::Document::new(&t.title, std::iter::once(&text)),
                );
            } else {
                scores.insert(id, rank::score(&terms, &t.title, &text));
            }
            heads.insert(id, (index, text));
        }
        let mut edges: Vec<_> = network
            .edges
            .iter()
            .map(|e| (e.source, e.target, e.weight))
            .collect();
        let mut ranked: BTreeMap<_, _> = match mode {
            Mode::Lexical => scores
                .into_iter()
                .filter(|(_, s)| *s > 0)
                .map(|(id, s)| (id, (s as f64, json!({"lexical":s}))))
                .collect(),
            Mode::Graph => propagate(&scores, &edges)
                .into_iter()
                .map(|(id, a)| {
                    (
                        id,
                        (a.total(), json!({"lexical":scores[&id],"activation":a})),
                    )
                })
                .collect(),
            Mode::Hybrid | Mode::Explore | Mode::Selective => {
                let learned = network.learned(&self.cfg.editors)?;
                edges.extend(learned.iter().map(|e| (e.source, e.target, e.weight)));
                let mut ranked = crate::hybrid::rank(
                    docs.iter().map(|(&id, d)| (id, d)).collect(),
                    &terms,
                    &edges,
                    mode,
                );
                for (&id, (_, components)) in &mut ranked {
                    components["learned"] = json!(
                        learned
                            .iter()
                            .filter(|e| e.target == id)
                            .collect::<Vec<_>>()
                    );
                }
                ranked
            }
        };
        if !matches!(mode, Mode::Lexical) && !ranked.is_empty() {
            self.verify_network(&network)?;
        }
        let mut hits = Vec::new();
        for (id, topic) in network.nodes {
            let Some((score, components)) = ranked.remove(&id) else {
                continue;
            };
            let (index, text) = heads.remove(&id).ok_or(Error::Incomplete)?;
            hits.push(Candidate {
                topic,
                score,
                components,
                index,
                text,
            });
        }
        Ok((sorted(hits), network.conflict))
    }
}
fn sorted(mut hits: Vec<Candidate>) -> Vec<Candidate> {
    hits.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(a.topic.id.cmp(&b.topic.id))
    });
    hits
}
