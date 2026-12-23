use crate::{Error, Result};
use url::Url;
#[derive(Clone)]
pub struct Config {
    pub base: Url,
    pub category: u64,
    pub related_categories: Vec<u64>,
    pub username: String,
    key: String,
    pub editors: Vec<u64>,
    pub write: bool,
    pub discover: bool,
}
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("category", &self.category)
            .field("key", &"[redacted]")
            .finish_non_exhaustive()
    }
}
impl Config {
    pub fn api_key_header(&self) -> Result<reqwest::header::HeaderValue> {
        let mut h = reqwest::header::HeaderValue::from_str(&self.key).map_err(|_| Error::Config)?;
        h.set_sensitive(true);
        Ok(h)
    }
    pub fn env() -> Result<Self> {
        Self::parse(|k| std::env::var(k).ok())
    }
    pub fn parse(get: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let required = |k| get(k).filter(|s| !s.trim().is_empty()).ok_or(Error::Config);
        let number = |v: &str| {
            v.parse::<u64>()
                .ok()
                .filter(|x| *x > 0)
                .ok_or(Error::Config)
        };
        let mut base = Url::parse(&required("CORTEX_BASE_URL")?).map_err(|_| Error::Config)?;
        let local = matches!(base.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if !(base.scheme() == "https" || base.scheme() == "http" && local)
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
            || base.path().contains('%')
        {
            return Err(Error::Config);
        }
        if !base.path().ends_with('/') {
            base.set_path(&format!("{}/", base.path()));
        }
        let discover = match get("CORTEX_DISCOVER").as_deref() {
            None | Some("0") => false,
            Some("1") => true,
            _ => return Err(Error::Config),
        };
        let category = number(&required("CORTEX_CATEGORY_ID")?)?;
        let mut related_categories = Vec::new();
        if let Some(ids) = get("CORTEX_RELATED_CATEGORY_IDS") {
            for value in ids.split(',') {
                let id = number(value)?;
                if discover
                    || id == category
                    || related_categories.contains(&id)
                    || related_categories.len() >= 15
                {
                    return Err(Error::Config);
                }
                related_categories.push(id);
            }
        }
        Ok(Self {
            discover,
            base,
            category,
            related_categories,
            username: required("CORTEX_API_USERNAME")?,
            key: required("CORTEX_API_KEY")?,
            editors: if discover {
                vec![]
            } else {
                required("CORTEX_EDITOR_IDS")?
                    .split(',')
                    .map(number)
                    .collect::<Result<_>>()?
            },
            write: match get("CORTEX_WRITE").as_deref() {
                None | Some("0") => false,
                Some("1") if !discover => true,
                _ => return Err(Error::Config),
            },
        })
    }
    pub fn api(&self, path: &str) -> Result<Url> {
        let u = self.base.join(path).map_err(|_| Error::Invalid)?;
        if u.origin() != self.base.origin()
            || !u.path().starts_with(&format!("{}api/", self.base.path()))
            || u.path().contains('%')
            || !u.username().is_empty()
            || u.password().is_some()
            || u.fragment().is_some()
        {
            return Err(Error::Invalid);
        }
        Ok(u)
    }
}
