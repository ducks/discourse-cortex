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
        for (&id, t) in &network.nodes {
            let (p, text) = fold(t, &self.cfg.editors)?.ok_or(Error::Incomplete)?;
            let index = t
                .posts
                .iter()
                .position(|item| item.id == p.id)
                .ok_or(Error::Incomplete)?;
            scores.insert(id, rank::score(&terms, &t.title, &text));
            heads.insert(id, (index, text));
        }
        let mut hits = Vec::new();
        let mut activated = match mode {
            Mode::Lexical => None,
            Mode::Graph => {
                let edges = network
                    .edges
                    .iter()
                    .map(|e| (e.source, e.target, e.weight))
                    .collect::<Vec<_>>();
                let output = propagate(&scores, &edges);
                if !output.is_empty() {
                    self.verify_network(&network)?
                }
                Some(output)
            }
        };
        for (id, topic) in network.nodes {
            let lexical = scores[&id];
            let (score, components) = match &mut activated {
                Some(map) => {
                    let Some(trace) = map.remove(&id) else {
                        continue;
                    };
                    (trace.total(), json!({"lexical":lexical,"activation":trace}))
                }
                None if lexical > 0 => (lexical as f64, json!({"lexical":lexical})),
                None => continue,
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
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then(a.topic.id.cmp(&b.topic.id))
        });
        Ok((hits, network.conflict))
    }
}
