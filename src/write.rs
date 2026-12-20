use crate::{Error, Result, discussion::Post, feed::id, http::Forum, marker};
use serde_json::{Value, json};
impl Forum {
    pub fn link(&self, topic: u64, number: u64) -> String {
        format!("{}t/-/{topic}/{number}", self.cfg.base)
    }
    pub fn receipt(&self, p: &Post, op: &str) -> Value {
        json!({"status":"published","op":op,"topicId":p.topic_id,"postId":p.id,"postNumber":p.post_number,"url":self.link(p.topic_id,p.post_number)})
    }
    pub fn writer(&self) -> Result<()> {
        if !self.cfg.write || !self.cfg.editors.contains(&self.viewer) {
            return Err(Error::Denied);
        }
        Ok(())
    }
    pub(crate) fn submit(&mut self, kind: &str, attrs: Value, op: &str) -> Result<Option<u64>> {
        let doc = json!({"data":{"type":kind,"attributes":attrs}});
        let unknown = || Error::Unknown(op.into());
        let (code, v) = self
            .request(&format!("api/{kind}"), Some(&doc))
            .map_err(|e| match e {
                Error::Denied | Error::Rate => e,
                _ => unknown(),
            })?;
        match code {
            201 => Ok(Some(id(&v["data"]).map_err(|_| unknown())?)),
            202 if v["meta"]["action"] == "enqueued" => Ok(None),
            422 => Err(Error::Validation(format!(
                "{} rejected fields",
                v["errors"].as_array().map_or(0, Vec::len)
            ))),
            _ => Err(unknown()),
        }
    }
    pub fn remember(&mut self, title: &str, text: &str, source: &str, op: &str) -> Result<Value> {
        self.writer()?;
        marker::op(op)?;
        marker::literal(title)?;
        let raw = format!(
            "{}\n\nSource: {}\n\nCortex v1 remember op={op}",
            marker::literal(text)?,
            marker::literal(source)?
        );
        for tid in self.ids(50)? {
            let t = self.topic(tid)?;
            for p in &t.posts {
                if p.user_id == self.viewer as i64
                    && p.paragraphs
                        .iter()
                        .any(|s| s.ends_with(&format!(" op={op}")))
                {
                    if p.post_number == 1
                        && t.title == title
                        && marker::opener(&p.paragraphs) == Some((text.to_owned(), source, op))
                    {
                        return Ok(self.receipt(p, op));
                    }
                    return Err(Error::Conflict);
                }
            }
        }
        let attrs = json!({"title":title,"categoryId":self.cfg.category,"raw":raw});
        let Some(tid) = self.submit("discussions", attrs, op)? else {
            return Ok(json!({"status":"pending","op":op}));
        };
        let t = self.topic(tid).map_err(|_| Error::Unknown(op.into()))?;
        let p = &t.posts[0];
        if p.user_id != self.viewer as i64
            || marker::opener(&p.paragraphs) != Some((text.to_owned(), source, op))
        {
            return Err(Error::Unknown(op.into()));
        }
        Ok(self.receipt(p, op))
    }
}
