use crate::{Error, Result, http::Forum};
use serde_json::Value;
use std::collections::BTreeSet;
pub fn id(v: &Value) -> Result<u64> {
    v["id"]
        .as_str()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|i| *i > 0)
        .ok_or(Error::Incomplete)
}
pub fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or(Error::Incomplete)
}
impl Forum {
    pub fn next(
        &self,
        link: &Value,
        path: &str,
        seen: &mut BTreeSet<String>,
    ) -> Result<Option<String>> {
        if link.is_null() {
            return Ok(None);
        }
        let href = link
            .as_str()
            .or_else(|| link["href"].as_str())
            .ok_or(Error::Incomplete)?;
        let url = self.cfg.api(href)?;
        let q = url.query().ok_or(Error::Incomplete)?;
        if !seen.insert(q.to_owned()) {
            return Err(Error::Incomplete);
        }
        Ok(Some(format!("{path}?{q}")))
    }
    pub fn ids(&mut self, limit: usize) -> Result<BTreeSet<u64>> {
        let mut out = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut next = Some(self.feed_path());
        while let Some(path) = next {
            let page = self.get(&path)?;
            for v in array(&page["data"])? {
                if v["type"] != "topic-summaries"
                    || v["attributes"]["categoryId"] != self.cfg.category
                {
                    return Err(Error::Denied);
                }
                out.insert(id(v)?);
                if out.len() > limit {
                    return Err(Error::Incomplete);
                }
            }
            next = self.next(&page["links"]["next"], "api/topic-summaries", &mut seen)?;
        }
        Ok(out)
    }
}
