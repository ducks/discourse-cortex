use crate::{
    Error, Result,
    discussion::{Post, Topic},
    http::Forum,
    marker,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn vote(p: &Post, edge: u64) -> Option<i8> {
    let [s] = p.paragraphs.as_slice() else {
        return None;
    };
    if p.reply_to_post_number != Some(edge) || p.post_number <= edge {
        return None;
    }
    let (delta, op) = s
        .strip_prefix(&format!("Cortex v1 reinforce edge={edge} delta="))?
        .split_once(" op=")?;
    marker::op(op).ok()?;
    match delta {
        "1" => Some(1),
        "-1" => Some(-1),
        _ => None,
    }
}
pub fn weight(topic: &Topic, anchor: &Post, editors: &[u64]) -> f64 {
    let mut voters = BTreeMap::new();
    for p in &topic.posts {
        if p.user_id == anchor.user_id || p.user_id <= 0 || !editors.contains(&(p.user_id as u64)) {
            continue;
        }
        if let Some(delta) = vote(p, anchor.post_number) {
            voters.insert(p.user_id, f64::from(delta));
        }
    }
    (1. + 0.25 * voters.values().sum::<f64>()).clamp(0.25, 2.)
}
impl Forum {
    pub fn reinforce(&mut self, topic: u64, edge: u64, delta: i8, op: &str) -> Result<Value> {
        self.writer()?;
        marker::op(op)?;
        if !matches!(delta, -1 | 1) || topic == 0 || edge < 2 {
            return Err(Error::Invalid);
        }
        let raw = format!("Cortex v1 reinforce edge={edge} delta={delta} op={op}");
        let mut replay = None;
        let mut topics = vec![];
        let ids = self.memory_ids()?;
        if ids.get(&topic) != Some(&self.cfg.category) {
            return Err(Error::Denied);
        }
        for (id, category) in ids {
            let t = self.topic_in(id, category)?;
            for p in &t.posts {
                if p.user_id == self.viewer as i64
                    && p.paragraphs
                        .iter()
                        .any(|s| s.ends_with(&format!(" op={op}")))
                {
                    if topic != id || vote(p, edge) != Some(delta) {
                        return Err(Error::Conflict);
                    }
                    replay = Some(self.receipt(p, op))
                }
            }
            topics.push(t);
        }
        let net = crate::graph::Network::build(topics, &self.cfg.editors)?;
        let anchor = net
            .edges
            .iter()
            .find(|e| e.source == topic && e.post_number == edge)
            .ok_or(Error::Invalid)?;
        let t = &net.nodes[&topic];
        if t.posts
            .iter()
            .any(|p| p.id == anchor.post_id && p.user_id == self.viewer as i64)
        {
            return Err(Error::Denied);
        }
        if let Some(v) = replay {
            return Ok(v);
        }
        if !t.reply {
            return Err(Error::Denied);
        }
        let attrs = json!({"topicId":topic,"replyToPostNumber":edge,"raw":raw});
        let Some(pid) = self.submit("discussion-posts", attrs, op)? else {
            return Ok(json!({"status":"pending","op":op}));
        };
        let t = self.topic(topic).map_err(|_| Error::Unknown(op.into()))?;
        let p = t
            .posts
            .iter()
            .find(|p| {
                p.id == pid && p.user_id == self.viewer as i64 && vote(p, edge) == Some(delta)
            })
            .ok_or_else(|| Error::Unknown(op.into()))?;
        Ok(self.receipt(p, op))
    }
}
