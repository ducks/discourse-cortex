pub mod memory;
pub mod review;
mod workspace;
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
    repo: Vec<PathBuf>,
    /// Find related specifications in other repositories by project/spec-id
    #[arg(long, group = "lookup")]
    related: Option<String>,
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
    implementation_commit: Option<String>,
    depends_on: Vec<String>,
    spec: Option<String>,
    validation: Vec<String>,
    acceptance: Vec<String>,
    evidence: Evidence,
}
#[derive(Default, Deserialize, Serialize)]
#[serde(untagged)]
enum Evidence {
    Paths(Vec<String>),
    Note(String),
    #[default]
    Missing,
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
    fn metadata(&self, head: &str) -> Result<(String, bool, Vec<String>)> {
        let paths = |sha: &str, root: &str| -> Result<Vec<String>> {
            let tree = self.git(&[
                "ls-tree",
                "-rz",
                "--name-only",
                sha,
                "--",
                &format!("{root}specs"),
                &format!("{root}records"),
            ])?;
            Ok(tree
                .split_terminator('\0')
                .filter(|p| {
                    let relative = p.strip_prefix(root).unwrap_or(p);
                    (relative.starts_with("specs/") && relative.ends_with(".arf"))
                        || (relative.starts_with("records/") && relative.ends_with(".toml"))
                })
                .map(str::to_owned)
                .collect())
        };
        let inline = paths(head, ".arf/")?;
        if !inline.is_empty() {
            return Ok((head.into(), true, inline));
        }
        let branch = self.rev("refs/heads/arf").map_err(|_| {
            Error::Validation("no committed .arf specs or records and no local arf branch".into())
        })?;
        let legacy = paths(&branch, "")?;
        Ok((branch, false, legacy))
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
    fn evidence(
        &mut self,
        repo: &Repo,
        id: &str,
        path: &str,
        rev: &str,
        files: &[String],
    ) -> Result<Value> {
        let mut evidence = vec![];
        if files.is_empty() {
            return Ok(json!(evidence));
        }
        if files.iter().any(|s| !valid_path(s)) {
            return Err(Error::Invalid);
        }
        let mut args = vec!["ls-tree", "-z", rev, "--"];
        args.extend(files.iter().map(String::as_str));
        let entries = repo.git(&args)?;
        let blobs: BTreeMap<_, _> = entries
            .split_terminator('\0')
            .filter_map(|s| {
                let (meta, file) = s.split_once('\t')?;
                let (kind, blob) = meta.rsplit_once(' ')?;
                matches!(kind, "100644 blob" | "100755 blob").then_some((file, blob))
            })
            .collect();
        for file in files {
            let Some(blob) = blobs.get(file.as_str()) else {
                self.issues
                    .push(format!("{path} missing evidence {file} at {rev}"));
                continue;
            };
            let key = format!("evidence:{rev}:{file}");
            let doc = json!({"kind":"evidence","path":file,"commit":rev,"blob":blob});
            self.nodes.insert(key.clone(), doc.clone());
            self.edge(id, "supported_by", &key);
            evidence.push(doc);
        }
        Ok(json!(evidence))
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
    if args.repo.len() > 1 {
        return workspace::run(args);
    }
    if args.related.is_some() {
        return Err(Error::Validation(
            "related requires multiple repositories".into(),
        ));
    }
    single(args, false)
}
fn single(args: Args, include_graph: bool) -> Result<Value> {
    let repo = Repo(args.repo[0].clone());
    if !repo.git(&["rev-parse", "--show-prefix"])?.trim().is_empty() {
        return Err(Error::Validation("use the repository root".into()));
    }
    let head = repo.rev("HEAD")?;
    let (arf, inline, paths) = repo.metadata(&head)?;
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
    let mut cochanged = BTreeSet::new();
    if let Some(o) = origin.as_ref().filter(|_| inline) {
        let files = repo.git(&[
            "diff-tree",
            "--root",
            "--no-commit-id",
            "--name-only",
            "-r",
            "-z",
            &o.commit,
            "--",
            ".arf/specs",
        ])?;
        cochanged.extend(files.split_terminator('\0').map(str::to_owned));
    }
    for path in &paths {
        let relative = path.strip_prefix(".arf/").unwrap_or(path);
        let spec = relative.starts_with("specs/");
        let raw = repo.git(&["cat-file", "blob", &format!("{arf}:{path}")])?;
        let record: Record = toml::from_str(&raw)
            .map_err(|_| Error::Validation(format!("invalid ARF metadata in {path}")))?;
        let ctx = &record.context;
        let kind = if spec { "spec" } else { "record" };
        let name = if spec {
            ctx.id.as_deref().unwrap_or_else(|| {
                relative
                    .trim_start_matches("specs/")
                    .trim_end_matches(".arf")
            })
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
            .or(ctx.implementation_commit.as_deref())
            .or(record.commit.as_deref())
            .or_else(|| {
                if spec {
                    None
                } else {
                    relative.split('/').nth(1)
                }
            });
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
                node["implementation"] = json!(sha);
                implementation = Some(sha);
            } else {
                graph.issues.push(format!(
                    "{path} unresolved or unreachable commit {reference}"
                ))
            }
        } else if inline && spec {
            let revision =
                repo.git(&["log", "-1", "--format=%H", "--no-merges", &head, "--", path])?;
            let revision = revision.trim();
            if !revision.is_empty() {
                graph.commit(&repo, revision)?;
                graph.edge(&id, "last_edited_in", &format!("commit:{revision}"));
                node["lastEditedIn"] = json!(revision);
            }
        } else if ctx.status.as_deref() == Some("complete") {
            graph.issues.push(format!("{path} missing commit"));
        }
        if let (Evidence::Paths(files), Some(rev)) = (
            &ctx.evidence,
            implementation
                .as_deref()
                .or(inline.then_some(head.as_str())),
        ) {
            node["evidence"] = graph.evidence(&repo, &id, path, rev, files)?;
        }
        graph.nodes.insert(id.clone(), node.clone());
        let score = if let Some(blame) = &origin {
            let level = if implementation.as_ref() == Some(&blame.commit) {
                let Some(level) = scope(&record, blame) else {
                    continue;
                };
                level
            } else if reference.is_none() && cochanged.contains(path) {
                graph.commit(&repo, &blame.commit)?;
                node["change"] = graph.nodes[&format!("commit:{}", blame.commit)].clone();
                "changed_together"
            } else {
                continue;
            };
            node["scope"] = json!(level);
            match level {
                "line" => 3,
                "file" => 2,
                "commit" => 1,
                _ => 0,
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
        if include_graph {
            node["key"] = json!(id);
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
    let mut out = json!({"head":head,"arf":arf,"layout":if inline{"inline"}else{"branch"},"issues":graph.issues});
    if origin.is_some() || query.is_some() || args.spec.is_some() {
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
        out["matches"] = json!(hits.into_iter().map(|(_, node)| node).collect::<Vec<_>>());
        if let Some(o) = origin {
            out["origin"] = json!(o);
            out["location"] = json!(args.why)
        }
    }
    if include_graph || out.get("matches").is_none() {
        out["nodes"] = json!(graph.nodes);
        out["edges"] = json!(graph.edges);
    }
    Ok(out)
}
