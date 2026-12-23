use crate::{
    Error, Result,
    discussion::{Post, Topic},
    fold::fold,
    http::Forum,
    marker,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Relation {
    Cites,
    DependsOn,
    Related,
}

fn parse(p: &Post) -> Option<(u64, Relation, &str)> {
    let [s] = p.paragraphs.as_slice() else {
        return None;
    };
    let (target, rest) = s
        .strip_prefix("Cortex v1 associate target=")?
        .split_once(" relation=")?;
    let (relation, op) = rest.split_once(" op=")?;
    let id = target.parse::<u64>().ok()?;
    if id == 0 || id == p.topic_id || id.to_string() != target {
        return None;
    }
    Some((
        id,
        serde_json::from_value(json!(relation)).ok()?,
        marker::op(op).ok()?,
    ))
}
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    pub source: u64,
    pub target: u64,
    pub relation: Relation,
    pub post_id: u64,
    pub post_number: u64,
    pub weight: f64,
}
pub struct Network {
    pub nodes: BTreeMap<u64, Topic>,
    pub edges: Vec<Edge>,
    pub conflict: bool,
}
impl Network {
    pub fn build(topics: Vec<Topic>, editors: &[u64]) -> Result<Self> {
        let mut nodes = BTreeMap::new();
        let mut conflict = false;
        for t in topics {
            match fold(&t, editors) {
                Ok(Some(_)) => {
                    nodes.insert(t.id, t);
                }
                Ok(None) => (),
                Err(Error::Conflict) => conflict = true,
                Err(e) => return Err(e),
            }
        }
        let mut unique = BTreeMap::new();
        for (&source, t) in &nodes {
            for p in &t.posts[1..] {
                if p.user_id <= 0 || !editors.contains(&(p.user_id as u64)) {
                    continue;
                }
                let Some((target, relation, _)) = parse(p) else {
                    continue;
                };
                if nodes.contains_key(&target) {
                    unique
                        .entry((source, target, relation))
                        .or_insert_with(|| Edge {
                            weight: crate::feedback::weight(t, p, editors),
                            source,
                            target,
                            relation,
                            post_id: p.id,
                            post_number: p.post_number,
                        });
                }
            }
        }
        Ok(Self {
            nodes,
            edges: unique.into_values().collect(),
            conflict,
        })
    }
}
impl Forum {
    pub fn network(&mut self) -> Result<Network> {
        let mut topics = vec![];
        for (id, category) in self.memory_ids()? {
            topics.push(self.topic_in(id, category)?)
        }
        Network::build(topics, &self.cfg.editors)
    }
    pub fn verify_network(&mut self, net: &Network) -> Result<()> {
        for (&id, t) in &net.nodes {
            if self.topic_in(id, t.category_id)? != *t {
                return Err(Error::Changed);
            }
        }
        if self.identity()? != self.viewer {
            return Err(Error::Denied);
        }
        Ok(())
    }
    pub fn graph(&mut self) -> Result<Value> {
        if self.cfg.discover {
            return self.discover(None);
        }
        let net = self.network()?;
        self.verify_network(&net)?;
        let nodes = net
            .nodes
            .values()
            .map(|t| {
                let mut node = json!({"topicId":t.id,"title":t.title});
                if !self.cfg.related_categories.is_empty() {
                    node["categoryId"] = json!(t.category_id);
                }
                node
            })
            .collect::<Vec<_>>();
        Ok(json!({"nodes":nodes,"edges":net.edges}))
    }
    pub fn associate(
        &mut self,
        source: u64,
        target: u64,
        relation: Relation,
        op: &str,
    ) -> Result<Value> {
        self.writer()?;
        marker::op(op)?;
        if source == 0 || target == 0 || source == target {
            return Err(Error::Invalid);
        }
        let ids = self.memory_ids()?;
        let category = *ids.get(&target).ok_or(Error::Denied)?;
        if ids.get(&source) != Some(&self.cfg.category) {
            return Err(Error::Denied);
        }
        for (id, origin) in ids {
            for p in self.topic_in(id, origin)?.posts {
                if p.user_id == self.viewer as i64
                    && p.paragraphs
                        .iter()
                        .any(|s| s.ends_with(&format!(" op={op}")))
                    && (id != source || parse(&p) != Some((target, relation, op)))
                {
                    return Err(Error::Conflict);
                }
            }
        }
        let dest = self.topic_in(target, category)?;
        fold(&dest, &self.cfg.editors)?.ok_or(Error::Invalid)?;
        let t = self.topic(source)?;
        let (head, _) = fold(&t, &self.cfg.editors)?.ok_or(Error::Invalid)?;
        for p in &t.posts[1..] {
            if p.user_id > 0
                && self.cfg.editors.contains(&(p.user_id as u64))
                && parse(p).is_some_and(|(id, r, _)| id == target && r == relation)
            {
                return Ok(self.receipt(p, op));
            }
        }
        if !t.reply {
            return Err(Error::Denied);
        }
        let name = serde_json::to_value(relation).map_err(|_| Error::Invalid)?;
        let raw = format!(
            "Cortex v1 associate target={target} relation={} op={op}",
            name.as_str().ok_or(Error::Invalid)?
        );
        let attrs = json!({"topicId":source,"replyToPostNumber":head.post_number,"raw":raw});
        let Some(pid) = self.submit("discussion-posts", attrs, op)? else {
            return Ok(json!({"status":"pending","op":op}));
        };
        let updated = self.topic(source).map_err(|_| Error::Unknown(op.into()))?;
        let post = updated
            .posts
            .iter()
            .find(|p| {
                p.id == pid
                    && p.user_id == self.viewer as i64
                    && parse(p) == Some((target, relation, op))
            })
            .ok_or_else(|| Error::Unknown(op.into()))?;
        Ok(self.receipt(post, op))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_visible_trusted_reply_anchors_the_relation() {
        let op = "9c3f9066-3751-463e-ad3b-da6f335cb878";
        let post = |topic_id, n, user_id, paragraphs| Post {
            id: topic_id * 10 + n,
            topic_id,
            post_number: n,
            user_id,
            like_count: 0,
            paragraphs,
            username: None,
            reply_to_post_number: None,
            created_at: String::new(),
            cooked: String::new(),
        };
        let topic = |id| Topic {
            category_id: 1,
            id,
            title: "Subject".into(),
            reply: true,
            posts: vec![post(
                id,
                1,
                1,
                vec![
                    "Current".into(),
                    "Source: test".into(),
                    format!("Cortex v1 remember op={op}"),
                ],
            )],
        };
        let mut t = topic(1);
        let relation = format!("Cortex v1 associate target=2 relation=cites op={op}");
        t.posts.extend([
            post(1, 2, 9, vec![relation.clone()]),
            post(1, 3, 1, vec![relation.replace("cites", "other")]),
            post(1, 4, 1, vec![relation.clone()]),
            post(1, 5, 1, vec![relation]),
        ]);
        let graph = Network::build(vec![topic(2), t.clone()], &[1]).unwrap();
        assert_eq!(graph.edges.len(), 1);
        assert_eq!(graph.edges[0].post_number, 4);
        t.posts.remove(3);
        assert_eq!(
            Network::build(vec![t.clone(), topic(2)], &[1])
                .unwrap()
                .edges[0]
                .post_number,
            5
        );
        assert!(Network::build(vec![t], &[1]).unwrap().edges.is_empty());
    }
}
