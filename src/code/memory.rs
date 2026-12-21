use super::{Error, Result, Value, json, valid_path};
use crate::{Config, fold::fold, http::Forum, marker};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
    project: String,
    path: String,
    head: String,
    verdict: Verdict,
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
}
#[derive(Deserialize)]
struct File {
    path: String,
}

pub fn run(args: Args) -> Result<Value> {
    let report: Report =
        serde_json::from_reader(std::fs::File::open(args.report).map_err(|_| Error::Invalid)?)
            .map_err(|_| {
                Error::Validation("expected a saved review report with project and files".into())
            })?;
    if !report.files.iter().any(|f| f.path == args.path) {
        return Err(Error::Invalid);
    }
    let op = marker::op(&args.op)?;
    let source = Source {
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

pub(super) fn lookup(project: &str, files: &[Value]) -> Result<Value> {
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
        decisions.push(
            json!({"source":record,"text":text,"topicId":id,"postId":post.id,
            "url":forum.link(id,post.post_number)}),
        );
    }
    Ok(json!(decisions))
}
