use crate::{
    Error, Result,
    discussion::{Post, Topic},
    http::Forum,
    marker,
};
use serde_json::{Value, json};
pub fn correction(p: &Post) -> Result<(u64, &str, Option<&str>)> {
    let [line, text] = p.paragraphs.as_slice() else {
        return Err(Error::Conflict);
    };
    let rest = line
        .strip_prefix("Cortex v1 correct base=")
        .ok_or(Error::Conflict)?;
    let (base, op) = match rest.split_once(" op=") {
        Some((base, id)) => (base, Some(marker::op(id).map_err(|_| Error::Conflict)?)),
        None => (rest, None),
    };
    let n = base.parse::<u64>().map_err(|_| Error::Conflict)?;
    if n.to_string() != base
        || text.trim().is_empty()
        || p.reply_to_post_number.is_some_and(|v| v != n)
    {
        return Err(Error::Conflict);
    }
    Ok((n, text, op))
}
pub fn fold<'a>(topic: &'a Topic, editors: &[u64]) -> Result<Option<(&'a Post, String)>> {
    let trusted = |p: &Post| p.user_id > 0 && editors.contains(&(p.user_id as u64));
    let first = topic.posts.first().ok_or(Error::Incomplete)?;
    if !trusted(first) {
        return Ok(None);
    }
    let Some((text, _, _)) = marker::opener(&first.paragraphs) else {
        return Ok(None);
    };
    let mut head = (first, text);
    for p in &topic.posts[1..] {
        if !trusted(p)
            || !p
                .paragraphs
                .first()
                .is_some_and(|s| s.starts_with("Cortex v"))
        {
            continue;
        }
        if p.paragraphs[0].starts_with("Cortex v1 useful ")
            || p.paragraphs[0].starts_with("Cortex v1 associate ")
            || p.paragraphs[0].starts_with("Cortex v1 reinforce ")
        {
            continue;
        }
        let (base, body, _) = correction(p)?;
        if base != head.0.post_number {
            return Err(Error::Conflict);
        }
        head = (p, body.to_owned())
    }
    Ok(Some(head))
}
impl Forum {
    pub fn resolve(&mut self, topic: u64) -> Result<Value> {
        let t = self.topic(topic)?;
        let (p, text) = fold(&t, &self.cfg.editors)?.ok_or(Error::Invalid)?;
        Ok(json!({"postNumber":p.post_number,"text":text,"postId":p.id}))
    }
    pub fn correct(&mut self, topic: u64, base: u64, text: &str, op: &str) -> Result<Value> {
        self.writer()?;
        marker::op(op)?;
        let raw = format!(
            "Cortex v1 correct base={base} op={op}\n\n{}",
            marker::literal(text)?
        );
        for tid in self.ids(50)? {
            let t = self.topic(tid)?;
            for p in &t.posts {
                if p.user_id == self.viewer as i64
                    && p.paragraphs
                        .iter()
                        .any(|s| s.ends_with(&format!(" op={op}")))
                {
                    if tid == topic && correction(p)? == (base, text, Some(op)) {
                        return Ok(self.receipt(p, op));
                    }
                    return Err(Error::Conflict);
                }
            }
        }
        let t = self.topic(topic)?;
        if !t.reply {
            return Err(Error::Denied);
        }
        let (current, _) = fold(&t, &self.cfg.editors)?.ok_or(Error::Invalid)?;
        if current.post_number != base {
            return Err(Error::Conflict);
        }
        let attrs = json!({"topicId":topic,"replyToPostNumber":base,"raw":raw});
        let Some(pid) = self.submit("discussion-posts", attrs, op)? else {
            return Ok(json!({"status":"pending","op":op}));
        };
        let t = self.topic(topic).map_err(|_| Error::Unknown(op.into()))?;
        let (p, body) = fold(&t, &self.cfg.editors)?.ok_or(Error::Conflict)?;
        if p.id != pid || body != text || p.user_id != self.viewer as i64 {
            return Err(Error::Conflict);
        }
        Ok(self.receipt(p, op))
    }
}
#[test]
fn quarantine() {
    let post = |n, author, raw: &str| Post {
        id: n,
        topic_id: 42,
        post_number: n,
        reply_to_post_number: None,
        user_id: author,
        like_count: 0,
        username: None,
        created_at: String::new(),
        cooked: raw.into(),
        paragraphs: crate::html::paragraphs(raw),
    };
    let first = post(
        1,
        1,
        "<p>original</p><p>Source: review</p><p>Cortex v1 remember op=9c3f9066-3751-463e-ad3b-da6f335cb878</p>",
    );
    let reply = "<p>Cortex v1 correct base=1</p><p>replacement</p>";
    let mut t = Topic {
        category_id: 1,
        id: 42,
        reply: true,
        title: String::new(),
        posts: vec![
            first,
            post(2, 2, reply),
            post(3, 1, &format!("<blockquote>{reply}</blockquote>")),
        ],
    };
    assert_eq!(fold(&t, &[1]).unwrap().unwrap().1, "original");
    for line in [
        "Cortex v2 correct base=1",
        "Cortex v1 correct base=7",
        "Cortex v1 correct base=x",
    ] {
        t.posts
            .push(post(4, 1, &format!("<p>{line}</p><p>other</p>")));
        assert!(fold(&t, &[1]).is_err());
        t.posts.pop();
    }
    t.posts.push(post(4, 1, reply));
    assert_eq!(fold(&t, &[1]).unwrap().unwrap().1, "replacement");
    t.posts.push(post(5, 1, reply));
    assert!(fold(&t, &[1]).is_err())
}
