use crate::{Config, Error, Result};
use reqwest::{blocking::Client, redirect::Policy};
use serde_json::Value;
use std::{
    io::Read,
    time::{Duration, Instant},
};
pub const VERSION: &str = "2026-08-31";
const MEDIA: &str = "application/vnd.api+json";
pub struct Forum {
    pub cfg: Config,
    client: Client,
    deadline: Instant,
    remaining: u64,
    pub viewer: u64,
    pub(crate) cursor: crate::events::Cursor,
}
impl Forum {
    pub fn connect(cfg: Config) -> Result<Self> {
        let client = Client::builder()
            .redirect(Policy::none())
            .retry(reqwest::retry::never())
            .no_proxy()
            .build()
            .map_err(|_| Error::Config)?;
        let mut f = Self {
            cfg,
            client,
            deadline: Instant::now() + Duration::from_secs(30),
            remaining: 8 * 1024 * 1024,
            viewer: 0,
            cursor: Default::default(),
        };
        f.viewer = f.identity()?;
        Ok(f)
    }
    pub fn get(&mut self, path: &str) -> Result<Value> {
        self.request(path, None).map(|(_, v)| v)
    }
    pub(crate) fn request(&mut self, path: &str, body: Option<&Value>) -> Result<(u16, Value)> {
        let url = self.cfg.api(path)?;
        for attempt in 0..3 {
            let timeout = self
                .deadline
                .checked_duration_since(Instant::now())
                .ok_or(Error::Incomplete)?;
            let req = if let Some(doc) = body {
                if !self.cfg.write && path != "api/event-polls" {
                    return Err(Error::Denied);
                }
                self.client
                    .post(url.clone())
                    .header("Content-Type", MEDIA)
                    .json(doc)
            } else {
                self.client.get(url.clone())
            };
            if std::env::var_os("CORTEX_TRACE").is_some() {
                eprintln!(
                    "{} {}",
                    if body.is_some() { "POST" } else { "GET" },
                    url.path()
                )
            }
            let result = req
                .timeout(timeout)
                .header("Accept", MEDIA)
                .header("Api-Version", VERSION)
                .header("Api-Key", self.cfg.api_key_header()?)
                .header("Api-Username", &self.cfg.username)
                .send();
            let res = match result {
                Ok(r) => r,
                Err(_) if body.is_none() && attempt < 2 => continue,
                Err(_) => return Err(Error::Incomplete),
            };
            let code = res.status().as_u16();
            if matches!(code, 429 | 500 | 502 | 503 | 504) && body.is_none() && attempt < 2 {
                let delay =
                    Duration::from_secs(res.headers().get("retry-after").map_or(Ok(1), |h| {
                        h.to_str()
                            .ok()
                            .and_then(|s| s.parse().ok())
                            .ok_or(Error::Rate)
                    })?);
                if delay >= self.deadline.saturating_duration_since(Instant::now()) {
                    return Err(Error::Rate);
                }
                std::thread::sleep(delay);
                continue;
            }
            match code {
                401 | 403 | 404 => return Err(Error::Denied),
                429 => return Err(Error::Rate),
                200 | 201 | 202 | 422 => (),
                _ => return Err(Error::Incomplete),
            }
            let mut buf = Vec::new();
            res.take(self.remaining + 1)
                .read_to_end(&mut buf)
                .map_err(|_| Error::Incomplete)?;
            self.remaining = self
                .remaining
                .checked_sub(buf.len() as u64)
                .ok_or(Error::Incomplete)?;
            let value = serde_json::from_slice(&buf).map_err(|_| Error::Incomplete)?;
            if body.is_none() && code != 200 {
                return Err(Error::Incomplete);
            }
            return Ok((code, value));
        }
        Err(Error::Incomplete)
    }
}
