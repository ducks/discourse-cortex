use super::{Error, Result, Value, json, valid_path};
use crate::{Config, fold::fold, http::Forum, marker};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

const PREFIX: &str = "Review v1 ";

#[derive(clap::Args)]
pub struct Args {
    /// Saved JSON output of review --diff
    #[arg(long)]
    report: PathBuf,
    /// Exact path from the report
    #[arg(long)]
    path: String,
    #[arg(long)]
    verdict: Verdict,
    /// Local decision key from related[].from
    #[arg(long, requires = "related")]
    from: Option<String>,
    /// Peer key from the same related entry
    #[arg(long, requires = "from")]
    related: Option<String>,
    /// Human summary, never extracted from a model response
    #[arg(long)]
    finding: String,
    #[arg(long)]
    reason: String,
    /// Stable operation UUID for retries
    #[arg(long)]
    op: String,
    /// Write to the configured Discourse memory category
    #[arg(long)]
    publish: bool,
}

#[derive(clap::ValueEnum, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Verdict {
    Accepted,
    Rejected,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    connection: Option<Connection>,
    project: String,
    path: String,
    head: String,
    verdict: Verdict,
}

#[derive(Serialize, Deserialize, PartialEq)]
struct Connection {
    from: String,
    key: String,
}

impl Source {
    fn valid(&self) -> bool {
        valid_path(&self.project)
            && !self.project.contains('/')
            && valid_path(&self.path)
            && matches!(self.head.len(), 40 | 64)
            && self.head.bytes().all(|b| b.is_ascii_hexdigit())
    }
}

#[derive(Deserialize)]
struct Report {
    project: String,
    head: String,
    files: Vec<File>,
    #[serde(default)]
    related: Vec<Connection>,
}
#[derive(Deserialize)]
struct File {
    #[serde(default)]
    matches: BTreeMap<String, serde::de::IgnoredAny>,
    path: String,
}

pub fn run(args: Args) -> Result<Value> {
    let report: Report =
        serde_json::from_reader(std::fs::File::open(args.report).map_err(|_| Error::Invalid)?)
            .map_err(|_| {
                Error::Validation("expected a saved review report with project and files".into())
            })?;
    let file = report
        .files
        .iter()
        .find(|f| f.path == args.path)
        .ok_or(Error::Invalid)?;
    let connection = args
        .from
        .zip(args.related)
        .map(|(from, key)| Connection { from, key });
    if connection.as_ref().is_some_and(|pair| {
        !file.matches.contains_key(&pair.from)
            || !report.related.contains(pair)
            || !pair.from.starts_with(&format!("{}/", report.project))
            || pair
                .key
                .split_once('/')
                .is_none_or(|(peer, _)| peer == report.project)
    }) {
        return Err(Error::Validation(
            "select a related pair from the reviewed path".into(),
        ));
    }
    let op = marker::op(&args.op)?;
    let source = Source {
        connection,
        project: report.project,
        path: args.path,
        head: report.head,
        verdict: args.verdict,
    };
    if !source.valid() {
        return Err(Error::Invalid);
    }
    let verdict = match source.verdict {
        Verdict::Accepted => "Accepted",
        Verdict::Rejected => "Rejected",
    };
    marker::literal(&args.finding)?;
    marker::literal(&args.reason)?;
    let title = format!(
        "{verdict} review decision {} {}",
        &source.head[..10],
        &op[..8]
    );
    let text = format!(
        "{verdict} finding: {} Reason: {}",
        args.finding, args.reason
    );
    let source = format!("{PREFIX}{}", json!(source));
    marker::literal(&text)?;
    marker::literal(&source)?;
    if !args.publish {
        return Ok(json!({"status":"draft","op":op,"title":title,"text":text,"source":source}));
    }
    Forum::connect(Config::env()?)?.remember(&title, &text, &source, op)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Decision {
    source: Source,
    text: String,
    topic_id: u64,
    post_id: u64,
    reviewer: i64,
    url: String,
}

pub(super) fn lookup(project: &str, files: &[Value]) -> Result<Vec<Decision>> {
    let cfg = Config::env()?;
    if cfg.discover {
        return Err(Error::Config);
    }
    let mut forum = Forum::connect(cfg)?;
    let mut decisions = vec![];
    for id in forum.ids(50)? {
        let topic = forum.topic(id)?;
        let first = topic.posts.first().ok_or(Error::Incomplete)?;
        let Some((_, source, _)) = marker::opener(&first.paragraphs) else {
            continue;
        };
        let Some(raw) = source.strip_prefix(PREFIX) else {
            continue;
        };
        let Ok(record) = serde_json::from_str::<Source>(raw) else {
            continue;
        };
        if !record.valid()
            || record.project != project
            || !files.iter().any(|f| f["path"] == record.path)
        {
            continue;
        }
        let Some((post, text)) = fold(&topic, &forum.cfg.editors)? else {
            continue;
        };
        decisions.push(Decision {
            source: record,
            text,
            topic_id: id,
            post_id: post.id,
            reviewer: first.user_id,
            url: forum.link(id, post.post_number),
        });
    }
    Ok(decisions)
}

pub(super) fn rank(related: &mut [Value], files: &[Value], decisions: &[Decision]) {
    for edge in related.iter_mut() {
        let mut latest = BTreeMap::new();
        for d in decisions {
            let Some(pair) = &d.source.connection else {
                continue;
            };
            if edge["from"] != pair.from
                || edge["key"] != pair.key
                || !files.iter().any(|file| {
                    file["path"] == d.source.path && file["matches"].get(&pair.from).is_some()
                })
            {
                continue;
            }
            // A correction edits the rationale, so only the opening topic orders votes.
            let vote = latest.entry(d.reviewer).or_insert(d);
            if d.topic_id > vote.topic_id {
                *vote = d;
            }
        }
        let mut accepted = vec![];
        let mut rejected = vec![];
        for d in latest.values() {
            match d.source.verdict {
                Verdict::Accepted => accepted.push(d.topic_id),
                Verdict::Rejected => rejected.push(d.topic_id),
            }
        }
        let weight =
            (1.0 + 0.25 * (accepted.len() as f64 - rejected.len() as f64)).clamp(0.25, 2.0);
        edge["feedback"] = json!({"accepted":accepted,"rejected":rejected,"weight":weight});
        edge["score"] = json!(edge["baseScore"].as_f64().unwrap() * weight);
    }
    related.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .unwrap()
            .total_cmp(&a["score"].as_f64().unwrap())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vote(reviewer: i64, topic_id: u64, verdict: Verdict) -> Decision {
        Decision {
            reviewer,
            topic_id,
            post_id: topic_id,
            text: String::new(),
            url: String::new(),
            source: Source {
                project: "here".into(),
                path: "file".into(),
                head: "a".repeat(40),
                verdict,
                connection: Some(Connection {
                    from: "here/spec:x".into(),
                    key: "peer/spec:y".into(),
                }),
            },
        }
    }

    #[test]
    fn latest_per_reviewer_requires_same_path_and_pair() {
        let mut edges = [json!({"from":"here/spec:x","key":"peer/spec:y","baseScore":2.0})];
        let files = [
            json!({"path":"file","matches":{"here/spec:x":{}}}),
            json!({"path":"other","matches":{}}),
        ];
        let mut votes = vec![
            vote(1, 3, Verdict::Accepted),
            vote(1, 1, Verdict::Rejected),
            vote(2, 2, Verdict::Rejected),
        ];
        let mut other = vote(1, 4, Verdict::Rejected);
        other.source.path = "other".into();
        votes.push(other);
        let mut different = vote(3, 5, Verdict::Accepted);
        different.source.connection.as_mut().unwrap().key = "peer/spec:z".into();
        votes.push(different);
        rank(&mut edges, &files, &votes);
        assert_eq!(
            edges[0]["feedback"],
            json!({"accepted":[3],"rejected":[2],"weight":1.0})
        );
        assert_eq!(edges[0]["score"], 2.0);
    }

    #[test]
    fn weights_are_bounded_and_recomputed_from_base() {
        let mut edges = [json!({"from":"here/spec:x","key":"peer/spec:y","baseScore":2.0})];
        let files = [json!({"path":"file","matches":{"here/spec:x":{}}})];
        for (verdict, expected) in [(Verdict::Accepted, 4.0), (Verdict::Rejected, 0.5)] {
            let votes: Vec<_> = (1..10)
                .map(|i| vote(i, i as u64, verdict.clone()))
                .collect();
            rank(&mut edges, &files, &votes);
            assert_eq!(edges[0]["score"], expected);
        }
        rank(&mut edges, &files, &[]);
        assert_eq!(edges[0]["score"], 2.0);
    }
}
