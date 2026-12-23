use crate::{Error, Result, http::Forum};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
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
        let mut out = BTreeMap::new();
        self.collect_feed(self.cfg.category, limit, &mut out)?;
        Ok(out.into_keys().collect())
    }
    pub(crate) fn memory_ids(&mut self) -> Result<BTreeMap<u64, u64>> {
        let mut out = BTreeMap::new();
        self.collect_feed(self.cfg.category, 50, &mut out)?;
        for category in self.cfg.related_categories.clone() {
            self.collect_feed(category, 50, &mut out)?;
        }
        Ok(out)
    }
    fn collect_feed(
        &mut self,
        category: u64,
        limit: usize,
        out: &mut BTreeMap<u64, u64>,
    ) -> Result<()> {
        let mut seen = BTreeSet::new();
        let mut next = Some(Self::feed_path(category));
        while let Some(path) = next {
            let page = self.get(&path)?;
            for v in array(&page["data"])? {
                add_summary(out, v, category, limit)?;
            }
            next = self.next(&page["links"]["next"], "api/topic-summaries", &mut seen)?;
        }
        Ok(())
    }
}

fn add_summary(out: &mut BTreeMap<u64, u64>, v: &Value, category: u64, limit: usize) -> Result<()> {
    if v["type"] != "topic-summaries" || v["attributes"]["categoryId"] != category {
        return Err(Error::Denied);
    }
    if out
        .insert(id(v)?, category)
        .is_some_and(|old| old != category)
    {
        return Err(Error::Changed);
    }
    if out.len() > limit {
        return Err(Error::Incomplete);
    }
    Ok(())
}

#[test]
fn feeds_share_a_budget_and_topics_cannot_change_categories() {
    let summary = |id: u64, category: u64| serde_json::json!({"type":"topic-summaries","id":id.to_string(),"attributes":{"categoryId":category}});
    let mut out = BTreeMap::new();
    add_summary(&mut out, &summary(1, 7), 7, 2).unwrap();
    add_summary(&mut out, &summary(2, 8), 8, 2).unwrap();
    add_summary(&mut out, &summary(2, 8), 8, 2).unwrap();
    assert_eq!(
        add_summary(&mut out, &summary(3, 7), 8, 2),
        Err(Error::Denied)
    );
    assert_eq!(
        add_summary(&mut out, &summary(1, 8), 8, 2),
        Err(Error::Changed)
    );
    assert_eq!(
        add_summary(&mut out, &summary(3, 8), 8, 2),
        Err(Error::Incomplete)
    );
}
