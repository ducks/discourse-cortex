use crate::{Error, Result, discussion::Post, fold::fold, graph::Network, http::Forum, marker};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn parse(p: &Post) -> Option<Vec<(u64, u64)>> {
    let [line] = p.paragraphs.as_slice() else {
        return None;
    };
    let (set, op) = line.strip_prefix("Cortex v1 useful ")?.split_once(" op=")?;
    marker::op(op).ok()?;
    let mut seen = BTreeSet::new();
    let mut pairs = vec![];
    for pair in set.split(',') {
        let (id, head) = pair.split_once(':')?;
        let id = id.parse::<u64>().ok()?;
        let head = head.parse::<u64>().ok()?;
        if id == 0 || head == 0 || !seen.insert(id) || pairs.len() == 5 {
            return None;
        }
        pairs.push((id, head));
    }
    (pairs.len() >= 2 && pairs[0].0 == p.topic_id).then_some(pairs)
}

impl Network {
    fn heads(&self, editors: &[u64]) -> Result<BTreeMap<u64, u64>> {
        self.nodes
            .iter()
            .map(|(&id, t)| Ok((id, fold(t, editors)?.ok_or(Error::Incomplete)?.0.id)))
            .collect()
    }
    pub(crate) fn learned(&self, editors: &[u64]) -> Result<Vec<Learned>> {
        let heads = self.heads(editors)?;
        let mut evidence = BTreeMap::<(u64, u64), Vec<u64>>::new();
        for t in self.nodes.values() {
            for p in &t.posts[1..] {
                if p.user_id <= 0 || !editors.contains(&(p.user_id as u64)) {
                    continue;
                }
                let Some(set) = parse(p) else { continue };
                if !set.iter().all(|(id, head)| heads.get(id) == Some(head)) {
                    continue;
                }
                for &(a, _) in &set {
                    for &(b, _) in &set {
                        if a != b {
                            evidence.entry((a, b)).or_default().push(p.id);
                        }
                    }
                }
            }
        }
        Ok(evidence
            .into_iter()
            .map(|((source, target), posts)| Learned {
                source,
                target,
                weight: 0.2 * posts.len().min(3) as f64,
                posts,
            })
            .collect())
    }
}

#[derive(serde::Serialize)]
pub(crate) struct Learned {
    pub source: u64,
    pub target: u64,
    pub weight: f64,
    posts: Vec<u64>,
}
impl Forum {
    pub fn useful(&mut self, ids: &[u64], op: &str) -> Result<Value> {
        self.writer()?;
        marker::op(op)?;
        if !(2..=5).contains(&ids.len()) || ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
            return Err(Error::Invalid);
        }
        let net = self.network()?;
        let source = net.nodes.get(&ids[0]).ok_or(Error::Denied)?;
        if source.category_id != self.cfg.category || !source.reply {
            return Err(Error::Denied);
        }
        let heads = net.heads(&self.cfg.editors)?;
        let pairs = ids
            .iter()
            .map(|id| {
                heads
                    .get(id)
                    .map(|head| format!("{id}:{head}"))
                    .ok_or(Error::Denied)
            })
            .collect::<Result<Vec<_>>>()?;
        let raw = format!("Cortex v1 useful {} op={op}", pairs.join(","));
        let suffix = format!(" op={op}");
        self.verify_network(&net)?;
        for t in net.nodes.values() {
            for p in &t.posts {
                if p.user_id == self.viewer as i64
                    && p.paragraphs.iter().any(|s| s.ends_with(&suffix))
                {
                    if p.topic_id == source.id && p.paragraphs == [raw.as_str()] {
                        return Ok(self.receipt(p, op));
                    }
                    return Err(Error::Conflict);
                }
            }
        }
        let attrs = json!({"topicId":source.id,"raw":raw});
        let Some(pid) = self.submit("discussion-posts", attrs, op)? else {
            return Ok(json!({"status":"pending","op":op}));
        };
        let unknown = || Error::Unknown(op.into());
        let t = self.topic(source.id).map_err(|_| unknown())?;
        let p = t
            .posts
            .iter()
            .find(|p| {
                p.id == pid && p.user_id == self.viewer as i64 && p.paragraphs == [raw.as_str()]
            })
            .ok_or_else(unknown)?;
        Ok(self.receipt(p, op))
    }
}
