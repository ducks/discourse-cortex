// Read both histories at fixed commits. Metadata is data, including validation commands.
use crate::{Error, Result, rank};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    process::Command,
};

#[derive(clap::Parser)]
pub struct Args {
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    /// Repository-relative path and committed line number
    #[arg(long, group = "lookup")]
    why: Option<String>,
    #[arg(long, group = "lookup")]
    spec: Option<String>,
    #[arg(long, group = "lookup")]
    query: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Anchor {
    path: String,
    lines: Option<[u32; 2]>,
}
#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Context {
    id: Option<String>,
    status: Option<String>,
    branch: Option<String>,
    commit: Option<String>,
    depends_on: Vec<String>,
    spec: Option<String>,
    validation: Vec<String>,
    acceptance: Vec<String>,
    evidence: Vec<String>,
}
#[derive(Deserialize, Serialize)]
struct Record {
    what: String,
    why: String,
    how: Option<String>,
    backup: Option<String>,
    commit: Option<String>,
    #[serde(default)]
    files: Vec<Anchor>,
    #[serde(default)]
    context: Context,
}

struct Repo(PathBuf);
impl Repo {
    fn git(&self, args: &[&str]) -> Result<String> {
        let out = Command::new("git")
            .current_dir(&self.0)
            .args([
                "--no-pager",
                "--literal-pathspecs",
                "-c",
                "core.quotePath=false",
            ])
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_COMMON_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            .output()
            .map_err(|_| Error::Incomplete)?;
        if !out.status.success() {
            return Err(Error::Validation(format!("git {} failed", args[0])));
        }
        String::from_utf8(out.stdout).map_err(|_| Error::Incomplete)
    }
    fn rev(&self, name: &str) -> Result<String> {
        Ok(self
            .git(&["rev-parse", "--verify", &format!("{name}^{{commit}}")])?
            .trim()
            .to_owned())
    }
    fn blame(&self, head: &str, location: &str) -> Result<Origin> {
        let (path, num) = location.rsplit_once(':').ok_or(Error::Invalid)?;
        let line = num.parse::<u32>().map_err(|_| Error::Invalid)?;
        if line == 0 || !valid_path(path) {
            return Err(Error::Invalid);
        }
        let data = self.git(&[
            "blame",
            "--line-porcelain",
            "-L",
            &format!("{line},{line}"),
            head,
            "--",
            path,
        ])?;
        let mut header = data.split_whitespace();
        let commit = header.next().ok_or(Error::Incomplete)?.to_owned();
        let line = header
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or(Error::Incomplete)?;
        let path = data
            .lines()
            .find_map(|s| s.strip_prefix("filename "))
            .ok_or(Error::Incomplete)?
            .to_owned();
        Ok(Origin { commit, line, path })
    }
}
fn valid_path(path: &str) -> bool {
    !path.starts_with('/')
        && !path.chars().any(char::is_control)
        && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}
#[derive(Serialize)]
struct Origin {
    commit: String,
    path: String,
    line: u32,
}
fn scope(record: &Record, origin: &Origin) -> Option<&'static str> {
    if record.files.is_empty() {
        return Some("commit");
    }
    let mut matched = None;
    for f in &record.files {
        if f.path == origin.path {
            match f.lines {
                Some([a, b]) if (a..=b).contains(&origin.line) => return Some("line"),
                None => matched = Some("file"),
                _ => (),
            }
        }
    }
    matched
}

#[derive(Default)]
struct Graph {
    nodes: BTreeMap<String, Value>,
    edges: Vec<Value>,
    issues: Vec<String>,
}
impl Graph {
    fn edge(&mut self, from: &str, relation: &str, to: &str) {
        self.edges
            .push(json!({"source":from,"relation":relation,"target":to}));
    }
    fn commit(&mut self, repo: &Repo, sha: &str) -> Result<()> {
        let id = format!("commit:{sha}");
        if self.nodes.contains_key(&id) {
            return Ok(());
        }
        let changes = repo.git(&[
            "diff-tree",
            "--root",
            "--first-parent",
            "-m",
            "--no-renames",
            "--no-commit-id",
            "--name-only",
            "-r",
            "-z",
            sha,
        ])?;
        let files: BTreeSet<_> = changes.split_terminator('\0').collect();
        let mut tests = vec![];
        for path in &files {
            let file = format!("file:{path}");
            self.nodes
                .entry(file.clone())
                .or_insert_with(|| json!({"kind":"file","path":path}));
            self.edge(&id, "changed", &file);
            if path.starts_with("tests/")
                || path.starts_with("spec/")
                || path.starts_with("test/")
                || path.starts_with("scripts/test-")
            {
                tests.push(path)
            }
        }
        let subject = repo.git(&["show", "-s", "--format=%s", sha])?;
        self.nodes.insert(
            id,
            json!({"kind":"commit","sha":sha,"subject":subject.trim(),"changed":files,"changedTests":tests}),
        );
        Ok(())
    }
}

pub fn run(args: Args) -> Result<Value> {
    let repo = Repo(args.repo);
    if !repo.git(&["rev-parse", "--show-prefix"])?.trim().is_empty() {
        return Err(Error::Validation("use the repository root".into()));
    }
    let head = repo.rev("HEAD")?;
    let arf = repo
        .rev("refs/heads/arf")
        .map_err(|_| Error::Validation("missing local arf branch".into()))?;
    let origin = args
        .why
        .as_ref()
        .map(|s| repo.blame(&head, s))
        .transpose()?;
    let query = args.query.as_deref().map(rank::words);
    if query.as_ref().is_some_and(BTreeSet::is_empty) {
        return Err(Error::Invalid);
    }
    let mut graph = Graph::default();
    let mut hits = vec![];
    let tree = repo.git(&[
        "ls-tree",
        "-rz",
        "--name-only",
        &arf,
        "--",
        "specs",
        "records",
    ])?;
    for path in tree.split_terminator('\0') {
        let spec = path.starts_with("specs/") && path.ends_with(".arf");
        if !(spec || path.starts_with("records/") && path.ends_with(".toml")) {
            continue;
        }
        let raw = repo.git(&["cat-file", "blob", &format!("{arf}:{path}")])?;
        let record: Record = toml::from_str(&raw)
            .map_err(|_| Error::Validation(format!("invalid ARF metadata in {path}")))?;
        let ctx = &record.context;
        let kind = if spec { "spec" } else { "record" };
        let name = if spec {
            ctx.id
                .as_deref()
                .unwrap_or_else(|| path.trim_start_matches("specs/").trim_end_matches(".arf"))
        } else {
            path
        };
        let id = format!("{kind}:{name}");
        if graph.nodes.contains_key(&id) {
            return Err(Error::Conflict);
        }
        let mut node = json!({"kind":kind,"source":path,"metadata":record});
        if spec {
            for dep in &ctx.depends_on {
                graph.edge(&id, "depends_on", &format!("spec:{dep}"))
            }
        }
        let reference = ctx
            .commit
            .as_deref()
            .or(record.commit.as_deref())
            .or_else(|| if spec { None } else { path.split('/').nth(1) });
        let mut implementation = None;
        if let Some(reference) = reference {
            let resolved = if (7..=64).contains(&reference.len())
                && reference.bytes().all(|b| b.is_ascii_hexdigit())
            {
                repo.rev(reference).ok().filter(|sha| {
                    sha.starts_with(&reference.to_ascii_lowercase())
                        && repo
                            .git(&["merge-base", "--is-ancestor", sha, &head])
                            .is_ok()
                })
            } else {
                None
            };
            if let Some(sha) = resolved {
                graph.commit(&repo, &sha)?;
                let commit = format!("commit:{sha}");
                graph.edge(
                    &id,
                    if spec { "implemented_by" } else { "documents" },
                    &commit,
                );
                let mut evidence = vec![];
                for file in &ctx.evidence {
                    if !valid_path(file) {
                        return Err(Error::Invalid);
                    }
                    let entry = repo.git(&["ls-tree", "-z", &sha, "--", file])?;
                    if !entry.starts_with("100644 blob ") && !entry.starts_with("100755 blob ") {
                        graph
                            .issues
                            .push(format!("{path} missing evidence {file} at {sha}"));
                        continue;
                    }
                    let blob = entry.split_whitespace().nth(2).ok_or(Error::Incomplete)?;
                    let key = format!("evidence:{sha}:{file}");
                    let doc = json!({"kind":"evidence","path":file,"commit":sha,"blob":blob});
                    graph.nodes.insert(key.clone(), doc.clone());
                    graph.edge(&id, "supported_by", &key);
                    evidence.push(doc);
                }
                node["evidence"] = json!(evidence);
                node["implementation"] = json!(sha);
                implementation = Some(sha);
            } else {
                graph.issues.push(format!(
                    "{path} unresolved or unreachable commit {reference}"
                ))
            }
        } else if ctx.status.as_deref() == Some("complete") {
            graph.issues.push(format!("{path} missing commit"))
        }
        graph.nodes.insert(id.clone(), node.clone());
        let score = if let Some(blame) = &origin {
            if implementation.as_ref() != Some(&blame.commit) {
                continue;
            }
            let Some(level) = scope(&record, blame) else {
                continue;
            };
            node["scope"] = json!(level);
            match level {
                "line" => 3,
                "file" => 2,
                _ => 1,
            }
        } else if let Some(wanted) = &args.spec {
            if !spec || name != wanted {
                continue;
            }
            1
        } else if let Some(terms) = &query {
            let score = rank::score(
                terms,
                &record.what,
                &format!(
                    "{name} {} {}",
                    record.why,
                    record.how.as_deref().unwrap_or("")
                ),
            );
            if score == 0 {
                continue;
            }
            node["score"] = json!(score);
            score
        } else {
            continue;
        };
        if let Some(sha) = implementation {
            node["change"] = graph.nodes[&format!("commit:{sha}")].clone();
        }
        hits.push((score, node));
    }
    graph.edges.retain(|e| {
        if graph.nodes.contains_key(e["target"].as_str().unwrap()) {
            true
        } else {
            graph
                .issues
                .push(format!("{} missing {}", e["source"], e["target"]));
            false
        }
    });
    let mut out = json!({"head":head,"arf":arf,"issues":graph.issues});
    if origin.is_some() || query.is_some() || args.spec.is_some() {
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
        out["matches"] = json!(hits.into_iter().map(|(_, node)| node).collect::<Vec<_>>());
        if let Some(o) = origin {
            out["origin"] = json!(o);
            out["location"] = json!(args.why)
        }
    } else {
        out["nodes"] = json!(graph.nodes);
        out["edges"] = json!(graph.edges);
    }
    Ok(out)
}
