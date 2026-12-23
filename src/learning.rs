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
        let mut events = vec![];
        for t in self.nodes.values() {
            for p in &t.posts[1..] {
                if p.user_id <= 0 || !editors.contains(&(p.user_id as u64)) {
                    continue;
                }
                let Some(set) = parse(p) else { continue };
                if !set.iter().all(|(id, head)| heads.get(id) == Some(head)) {
                    continue;
                }
                events.push((p.id, p.user_id, set.into_iter().map(|(id, _)| id).collect()));
            }
        }
        Ok(consolidate(events))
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
// Count visible confirmations, not post IDs. Gaps could reflect private traffic.
fn consolidate(mut events: Vec<(u64, i64, Vec<u64>)>) -> Vec<Learned> {
    events.sort_unstable_by_key(|e| std::cmp::Reverse(e.0));
    let mut seen = BTreeSet::new();
    let mut pairs = BTreeMap::<(u64, u64), Learned>::new();
    for (age, (post, editor, ids)) in events.into_iter().take(64).enumerate() {
        for &source in &ids {
            for &target in &ids {
                if source == target || !seen.insert((source, target, editor)) {
                    continue;
                }
                let link = pairs.entry((source, target)).or_insert_with(|| Learned {
                    source,
                    target,
                    weight: 0.,
                    posts: vec![],
                });
                if link.posts.len() < 3 {
                    link.posts.push(post);
                    link.weight += 0.2 * 0.5f64.powf(age as f64 / 16.);
                }
            }
        }
    }
    pairs.into_values().collect()
}

#[test]
fn repeated_use_is_capped_and_old_evidence_expires() {
    let mut events = vec![(1, 9, vec![1, 2]), (2, 9, vec![1, 2])];
    let repeated = consolidate(events.clone());
    assert_eq!(repeated.len(), 2);
    assert_eq!(repeated[0].posts, vec![2]);
    assert_eq!(repeated[0].weight, 0.2);
    events.push((3, 10, vec![1, 2]));
    let strong = consolidate(events.clone())[0].weight;
    assert!(strong > 0.2 && strong < 0.4);
    events.extend((4..20).map(|n| (n, 9, vec![3, n])));
    assert!((consolidate(events.clone())[0].weight - strong / 2.).abs() < 1e-9);
    events.extend((20..68).map(|n| (n, 9, vec![3, n])));
    assert!(
        consolidate(events)
            .iter()
            .all(|e| e.source != 1 && e.target != 1)
    );
}
