use crate::{Error, Result, discussion::Topic, fold::fold, http::Forum, rank};
pub struct Candidate {
    pub topic: Topic,
    pub score: usize,
    pub index: usize,
    pub text: String,
}
impl Forum {
    pub fn candidates(&mut self, query: &str) -> Result<(Vec<Candidate>, bool)> {
        let terms = rank::words(query);
        if terms.is_empty() || query.len() > 4096 {
            return Err(Error::Invalid);
        }
        let mut matches = vec![];
        let mut conflict = false;
        for tid in self.ids(50)? {
            let t = self.topic(tid)?;
            match fold(&t, &self.cfg.editors) {
                Ok(Some((post, text))) => {
                    let score = rank::score(&terms, &t.title, &text);
                    if score > 0 {
                        let index = t
                            .posts
                            .iter()
                            .position(|p| p.id == post.id)
                            .ok_or(Error::Incomplete)?;
                        matches.push(Candidate {
                            topic: t,
                            index,
                            text,
                            score,
                        });
                    }
                }
                Ok(None) => (),
                Err(Error::Conflict) => conflict = true,
                Err(e) => return Err(e),
            }
        }
        matches.sort_by_key(|c| (std::cmp::Reverse(c.score), c.topic.id));
        Ok((matches, conflict))
    }
}
