use crate::activation::Mode;
use crate::{Error, Result, http::Forum};
use serde_json::{Value, json};
pub(crate) fn truncate(s: &str, n: usize) -> &str {
    let mut len = n.min(s.len());
    while !s.is_char_boundary(len) {
        len -= 1
    }
    &s[..len]
}
impl Forum {
    pub fn recall(&mut self, query: &str, limit: usize, explain: bool) -> Result<Value> {
        self.recall_mode(query, limit, explain, Mode::Lexical)
    }
    pub fn recall_mode(
        &mut self,
        query: &str,
        limit: usize,
        explain: bool,
        mode: Mode,
    ) -> Result<Value> {
        if !(1..=10).contains(&limit) {
            return Err(Error::Invalid);
        }
        for _ in 0..2 {
            let result = if self.cfg.discover {
                self.discover(Some((query, mode, limit, explain)))
            } else {
                self.read_once(query, limit, explain, mode)
            };
            match result {
                Err(Error::Changed) => continue,
                other => return other,
            }
        }
        Err(Error::Changed)
    }
    fn read_once(&mut self, query: &str, limit: usize, explain: bool, mode: Mode) -> Result<Value> {
        let (items, conflict) = self.candidates(query, mode)?;
        let mut truncated = items.len() > limit;
        let mut budget = 4096;
        let mut hits = vec![];
        for item in items.iter().take(limit) {
            let tid = item.topic.id;
            if matches!(mode, Mode::Lexical) {
                match self.topic_in(tid, item.topic.category_id) {
                    Ok(t) if t == item.topic => (),
                    Ok(_) | Err(Error::Denied) => return Err(Error::Changed),
                    Err(e) => return Err(e),
                }
            }
            let post = &item.topic.posts[item.index];
            let excerpt = truncate(&item.text, 500.min(budget));
            truncated |= excerpt.len() != item.text.len();
            if excerpt.is_empty() {
                break;
            }
            budget -= excerpt.len();
            let mut hit = json!({"topicId":tid,"postId":post.id,"postNumber":post.post_number,"authorId":post.user_id,"url":self.link(tid,post.post_number),"excerpt":excerpt,"score":item.score});
            if !self.cfg.related_categories.is_empty() {
                hit["categoryId"] = json!(item.topic.category_id);
            }
            if explain {
                hit["components"] = item.components.clone()
            }
            hits.push(hit)
        }
        if self.identity()? != self.viewer {
            return Err(Error::Denied);
        }
        Ok(json!({"status":if conflict{"conflict"}else{"ok"},"hits":hits,"truncated":truncated}))
    }
}
#[test]
fn multibyte() {
    assert_eq!(truncate("a界b", 3), "a");
    assert_eq!(truncate("界", 2), "")
}
