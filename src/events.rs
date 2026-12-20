use crate::{Config, Error, Result, http::Forum};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, VecDeque},
    time::{Duration, Instant},
};
use uuid::Uuid;

type Positions = BTreeMap<String, u64>;

#[derive(Default)]
pub(crate) struct Cursor {
    channels: Positions,
    incomplete: bool,
}
impl Cursor {
    pub fn session(&mut self, value: &Value) {
        if !self.channels.is_empty() {
            return;
        }
        for key in [
            "/latest", "/new", "/delete", "/destroy", "/recover", "/unread",
        ] {
            if let Some(id) = value[key].as_u64() {
                self.channels.insert(key.to_string(), id);
            }
        }
        self.incomplete = !self.channels.contains_key("/latest");
    }
    pub fn topic(&mut self, id: u64, value: &Value) {
        if let Some(pos) = value.as_u64() {
            self.channels.entry(format!("/topic/{id}")).or_insert(pos);
        } else {
            self.incomplete = true
        }
    }
    fn changed(&self, forum: &mut Forum, client: &str) -> Result<bool> {
        let entries: Vec<_> = self.channels.iter().collect();
        for chunk in entries.chunks(32) {
            let positions: BTreeMap<_, _> = chunk.iter().copied().collect();
            let body = json!({"data":{"type":"event-polls","attributes":{"clientId":client,"positions":positions}}});
            let (code, reply) = forum.request("api/event-polls", Some(&body))?;
            let data = &reply["data"];
            if code != 200 || data["type"] != "event-polls" || data["id"] != client {
                return Err(Error::Incomplete);
            }
            // A cursor reset (/__status) and an ordinary event both require a new snapshot.
            if !data["attributes"]["events"]
                .as_array()
                .ok_or(Error::Incomplete)?
                .is_empty()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

struct Watch {
    id: String,
    viewer: u64,
    cursor: Cursor,
    started: Instant,
    checked: Option<Instant>,
    dirty: bool,
}

#[derive(Default)]
pub(crate) struct Watches {
    active: VecDeque<Watch>,
    retry: Option<Instant>,
}
impl Watches {
    pub fn start(&mut self, forum: Forum) -> Value {
        let id = Uuid::new_v4().simple().to_string();
        if self.active.len() >= 8 {
            self.active.pop_front();
        }
        self.active.push_back(Watch {
            id: id.clone(),
            viewer: forum.viewer,
            cursor: forum.cursor,
            started: Instant::now(),
            checked: None,
            dirty: false,
        });
        json!(id)
    }
    pub fn check(&mut self, config: &Config, id: &str) -> Result<Value> {
        let Some(w) = self.active.iter_mut().find(|w| w.id == id) else {
            return Ok(json!({"changed":true}));
        };
        if w.dirty || w.started.elapsed() >= Duration::from_secs(60) {
            return Ok(json!({"changed":true}));
        }
        if w.cursor.incomplete || self.retry.is_some_and(|t| Instant::now() < t) {
            return Ok(json!({"changed":false,"fallback":true}));
        }
        if w.checked
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return Ok(json!({"changed":false}));
        }
        w.checked = Some(Instant::now());
        let mut forum = Forum::connect(config.clone())?;
        if forum.viewer != w.viewer {
            self.active.clear();
            return Err(Error::Denied);
        }
        match w.cursor.changed(&mut forum, &w.id) {
            Ok(changed) => {
                w.dirty = changed;
                Ok(json!({"changed":changed}))
            }
            Err(_) => {
                // A scope denial and a newly private topic can both produce 403.
                self.retry = Some(Instant::now() + Duration::from_secs(60));
                w.dirty = true;
                Ok(json!({"changed":true,"fallback":true}))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verification_reads_do_not_skip_intervening_events() {
        let mut cursor = Cursor::default();
        cursor.session(&json!({"/latest": 3, "/notification/1": 22}));
        cursor.topic(7, &json!(0));
        cursor.topic(7, &json!(8));
        cursor.session(&json!({"/latest": 9}));
        assert_eq!(
            cursor.channels,
            BTreeMap::from([("/latest".into(), 3), ("/topic/7".into(), 0)])
        );
        assert!(!cursor.incomplete);
        cursor.topic(8, &Value::Null);
        assert!(cursor.incomplete);
    }

    #[test]
    fn missing_positions_fall_back_until_periodic_rescan() {
        let config = Config::parse(|name| match name {
            "CORTEX_BASE_URL" => Some("http://127.0.0.1/".into()),
            "CORTEX_CATEGORY_ID" | "CORTEX_DISCOVER" | "CORTEX_API_KEY" | "CORTEX_API_USERNAME" => {
                Some("1".into())
            }
            _ => None,
        })
        .unwrap();
        let mut watches = Watches::default();
        let mut cursor = Cursor::default();
        cursor.session(&Value::Null);
        cursor.topic(1, &json!(3));
        watches.active.push_back(Watch {
            id: "test".into(),
            viewer: 1,
            cursor,
            started: Instant::now(),
            checked: None,
            dirty: false,
        });
        assert_eq!(
            watches.check(&config, "test").unwrap(),
            json!({"changed":false,"fallback":true})
        );
        watches.active[0].started -= Duration::from_secs(61);
        assert_eq!(
            watches.check(&config, "test").unwrap(),
            json!({"changed":true})
        );
        assert_eq!(
            watches.check(&config, "expired").unwrap(),
            json!({"changed":true})
        );
    }
}
