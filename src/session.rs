use crate::{
    Error, Result,
    http::{Forum, VERSION},
};
use serde_json::{Value, json};
impl Forum {
    pub fn identity(&mut self) -> Result<u64> {
        let data = self.get("api/sessions/current")?;
        self.cursor
            .session(&data["data"]["attributes"]["channelPositions"]);
        viewer(
            &data["data"]["attributes"]["currentUser"],
            &self.cfg.username,
        )
    }
}
fn viewer(user: &Value, name: &str) -> Result<u64> {
    if user["username"] != name {
        return Err(Error::Denied);
    }
    user["id"]
        .as_u64()
        .filter(|id| *id > 0)
        .ok_or(Error::Denied)
}
impl Forum {
    pub fn feed_path(category: u64) -> String {
        format!(
            "api/topic-summaries?filter[categoryId]={}&page[size]=50",
            category
        )
    }
    pub fn doctor(&mut self, sentinel: u64) -> Result<Value> {
        let feed = self.get(&Self::feed_path(self.cfg.category))?;
        let topic = self.get(&format!("api/discussions/{sentinel}"))?;
        if !feed["data"].is_array()
            || topic["data"]["id"]
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
                != Some(sentinel)
            || topic["data"]["attributes"]["categoryId"] != self.cfg.category
        {
            return Err(Error::Denied);
        }
        Ok(json!({"version":VERSION,"viewer":self.viewer,"session":200,"feed":200,"sentinel":200}))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn guest_is_denied() {
        assert!(super::viewer(&serde_json::Value::Null, "writer").is_err())
    }
}
