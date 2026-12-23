use crate::{
    Error, Result,
    feed::{array, id},
    html,
    http::Forum,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Deserialize, Serialize, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    #[serde(default)]
    pub id: u64,
    pub topic_id: u64,
    pub post_number: u64,
    pub reply_to_post_number: Option<u64>,
    pub user_id: i64,
    #[serde(default)]
    pub like_count: u64,
    pub username: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing)]
    pub cooked: String,
    #[serde(skip_deserializing)]
    pub paragraphs: Vec<String>,
}
#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct Topic {
    #[serde(skip)]
    pub category_id: u64,
    pub id: u64,
    pub title: String,
    pub reply: bool,
    pub posts: Vec<Post>,
}
fn add(posts: &mut BTreeMap<u64, Post>, v: &Value, topic: u64) -> Result<()> {
    let mut p: Post =
        serde_json::from_value(v["attributes"].clone()).map_err(|_| Error::Incomplete)?;
    if p.topic_id != topic || v["type"] != "discussion-posts" || p.post_number == 0 {
        return Err(Error::Incomplete);
    }
    p.id = id(v)?;
    if posts.get(&p.post_number).is_some_and(|old| old != &p) {
        return Err(Error::Incomplete);
    }
    posts.insert(p.post_number, p);
    if posts.len() > 200 {
        return Err(Error::Incomplete);
    }
    Ok(())
}
impl Forum {
    pub fn topic(&mut self, topic: u64) -> Result<Topic> {
        self.topic_in(topic, self.cfg.category)
    }
    pub(crate) fn topic_in(&mut self, topic: u64, category: u64) -> Result<Topic> {
        let mut data = self.raw_topic_in(topic, category)?;
        for post in &mut data.posts {
            post.paragraphs = html::paragraphs(&post.cooked);
        }
        Ok(data)
    }
    pub(crate) fn raw_topic(&mut self, topic: u64) -> Result<Topic> {
        self.raw_topic_in(topic, self.cfg.category)
    }
    fn raw_topic_in(&mut self, topic: u64, category: u64) -> Result<Topic> {
        let page = self.get(&format!("api/discussions/{topic}?include=posts"))?;
        self.cursor.topic(topic, &page["meta"]["messageBusLastId"]);
        let data = &page["data"];
        let attrs = &data["attributes"];
        if id(data)? != topic || data["type"] != "discussions" || attrs["categoryId"] != category {
            return Err(Error::Denied);
        }
        let mut posts = BTreeMap::new();
        for v in array(&page["included"])? {
            add(&mut posts, v, topic)?
        }
        let mut seen = BTreeSet::new();
        let path = format!("api/discussions/{topic}/posts");
        let mut next = self.next(
            &data["relationships"]["posts"]["links"]["next"],
            &path,
            &mut seen,
        )?;
        while let Some(href) = next {
            let more = self.get(&href)?;
            for v in array(&more["data"])? {
                add(&mut posts, v, topic)?
            }
            next = self.next(&more["links"]["next"], &path, &mut seen)?;
        }
        if !posts.contains_key(&1) {
            return Err(Error::Incomplete);
        }
        Ok(Topic {
            category_id: category,
            id: topic,
            title: attrs["title"].as_str().ok_or(Error::Incomplete)?.into(),
            reply: attrs["canReply"] == true,
            posts: posts.into_values().collect(),
        })
    }
}
#[test]
fn duplicate_number() {
    let mut posts = BTreeMap::new();
    let mut v = serde_json::json!({"type":"discussion-posts","id":"1","attributes":{"topicId":1,"postNumber":1,"userId":1,"createdAt":"today","cooked":"<p>x</p>"}});
    add(&mut posts, &v, 1).unwrap();
    v["id"] = "2".into();
    assert!(add(&mut posts, &v, 1).is_err())
}
