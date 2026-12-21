use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

struct Repo(PathBuf);
impl Repo {
    fn git(&self, args: &[&str]) -> String {
        let r = Command::new("git")
            .current_dir(&self.0)
            .args([
                "-c",
                "user.name=Cortex Fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        String::from_utf8(r.stdout).unwrap().trim().to_owned()
    }
    fn run(&self, args: &[&str]) -> Value {
        let r = Command::new(env!("CARGO_BIN_EXE_cortex"))
            .current_dir(&self.0)
            .arg("code")
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .output()
            .unwrap();
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        serde_json::from_slice(&r.stdout).unwrap()
    }
    fn save(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn commit(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-m", "fixture"]);
    }
    fn new() -> Self {
        let r = Repo(std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()));
        fs::create_dir(&r.0).unwrap();
        r.git(&["init", "-b", "main"]);
        r.save(
            "before.rs",
            "first line\nsecond line\nthird line\nfourth line\nfifth line\n",
        );
        r.save("tests/real.rs", "test");
        r.save("proof.md", "baseline");
        r.commit();
        let sha = r.git(&["rev-parse", "HEAD"]);
        r.git(&["mv", "before.rs", "after.rs"]);
        r.save(
            "after.rs",
            "prefix\nfirst line\nsecond line\nthird line\nfourth line\nfifth line\n",
        );
        r.save("proof.md", "changed later");
        r.commit();
        r.git(&["switch", "--orphan", "arf"]);
        r.save(
            "specs/work.arf",
            &format!(
                r#"what = "Add checkpoints"
why = "Retain history"
[context]
id = "work"
commit = "{sha}"
depends_on = ["future"]
validation = ["touch forbidden"]
evidence = ["proof.md","missing.md"]
"#
            ),
        );
        r.save(
            "specs/future.arf",
            "what='Plan'\nwhy='Explain'\n[context]\nid='future'\nstatus='planned'",
        );
        r.save(
            &format!("records/{}/agent.toml", &sha[..8]),
            "what='Anchor'\nwhy='Local'\n[[files]]\npath='before.rs'\nlines=[2,2]",
        );
        r.save(
            "specs/stale.arf",
            "what='Stale'\nwhy='History'\n[context]\ncommit='deadbeef'\ndepends_on=['absent']",
        );
        r.commit();
        r.git(&["switch", "main"]);
        r
    }
}
impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
#[test]
fn blame_follows_renames_and_limits_anchors() {
    let repo = Repo::new();
    repo.save("after.rs", "uncommitted\n");
    let v = repo.run(&["--why", "after.rs:3"]);
    assert_eq!(v["origin"]["path"], "before.rs");
    assert_eq!(v["origin"]["line"], 2);
    assert_eq!(v["matches"][0]["scope"], "line");
    let s = &v["matches"][1];
    assert_eq!(s["scope"], "commit");
    assert_eq!(s["metadata"]["why"], "Retain history");
    assert_eq!(s["change"]["changedTests"][0], "tests/real.rs");
    assert_eq!(
        s["evidence"][0]["blob"],
        repo.git(&["rev-parse", "HEAD~1:proof.md"])
    );
    assert_eq!(
        repo.run(&["--why", "after.rs:2"])["matches"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        repo.run(&["--why", "after.rs:1"])["matches"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!repo.0.join("forbidden").exists());
}
#[test]
fn graph_and_lookups_keep_stale_edges_out() {
    let repo = Repo::new();
    let g = repo.run(&[]);
    let nodes = g["nodes"].as_object().unwrap();
    assert!(nodes["spec:stale"].get("implementation").is_none());
    assert_eq!(g["issues"].as_array().unwrap().len(), 3);
    for e in g["edges"].as_array().unwrap() {
        for field in ["source", "target"] {
            assert!(nodes.contains_key(e[field].as_str().unwrap()))
        }
    }
    assert_eq!(
        repo.run(&["--query", "checkpoints"])["matches"][0]["source"],
        "specs/work.arf"
    );
    assert_eq!(
        repo.run(&["--spec", "future"])["matches"][0]["metadata"]["context"]["status"],
        "planned"
    );
}

#[test]
fn code_server_uses_only_startup_repo() {
    use std::{io::Write, process::Stdio};
    let repo = Repo::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cortex-code-mcp"))
        .arg("--repo")
        .arg(&repo.0)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for (id, name, arguments) in [
        (1, "code_why", serde_json::json!({"value":"after.rs:3"})),
        (
            2,
            "code_spec",
            serde_json::json!({"value":"work","repo":".."}),
        ),
        (3, "code_search", serde_json::json!({"value":"checkpoints"})),
        (4, "code_spec", serde_json::json!({"value":"work"})),
    ] {
        writeln!(input,"{}",serde_json::json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}})).unwrap()
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let replies: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    let data = |i: usize| {
        serde_json::from_str::<Value>(replies[i]["result"]["content"][0]["text"].as_str().unwrap())
            .unwrap()
    };
    assert_eq!(data(0)["matches"][0]["scope"], "line");
    assert!(replies[1].to_string().contains("invalid_input"));
    assert_eq!(data(2)["total"], 1);
    assert_eq!(data(3)["matches"][0]["metadata"]["why"], "Retain history");
}

#[test]
fn tracked_folder_wins_and_cochanges_are_not_implementation_claims() {
    let repo = Repo::new();
    repo.save("new.rs", "feature\n");
    repo.save(
        ".arf/specs/feature.arf",
        r#"what="New feature"
why="Run independently"
[context]
status="complete"
evidence=["proof.md"]
"#,
    );
    repo.commit();
    let first = repo.git(&["rev-parse", "HEAD"]);
    repo.save(
        ".arf/specs/feature.arf",
        r#"what="New feature"
why="Clarify previous change"
[context]
status="complete"
evidence=["proof.md"]
"#,
    );
    repo.save(
        ".arf/specs/declared.arf",
        &format!(
            r#"what="Declared feature"
why="Account for tests"
[context]
implementation_commit="{}"
evidence="The test run passed"
"#,
            &first[..8]
        ),
    );
    repo.save(
        &format!(".arf/records/{}/record.toml", &first[..8]),
        "what='Record'\nwhy='History'",
    );
    repo.commit();
    repo.save(".arf/specs/feature.arf", "invalid local edit");
    let graph = repo.run(&[]);
    assert_eq!(graph["layout"], "inline");
    assert_eq!(graph["arf"], graph["head"]);
    assert!(graph["nodes"].get("spec:work").is_none());
    assert_eq!(
        graph["nodes"]["spec:feature"]["lastEditedIn"],
        graph["head"]
    );
    assert_eq!(
        graph["nodes"]["spec:feature"]["evidence"][0]["commit"],
        graph["head"]
    );
    assert_eq!(graph["nodes"]["spec:declared"]["implementation"], first);
    assert_eq!(
        graph["nodes"]["spec:declared"]["metadata"]["context"]["evidence"],
        "The test run passed"
    );
    assert_eq!(graph["issues"], serde_json::json!([]));
    let result = repo.run(&["--why", "new.rs:1"]);
    let hits = result["matches"].as_array().unwrap();
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[2]["scope"], "changed_together");
    assert!(hits[2].get("implementation").is_none());
    assert_eq!(hits[2]["change"]["sha"], first);
}

#[test]
fn workspace_separates_identical_ids_and_restricts_lookups() {
    let a = Repo::new();
    let b = Repo::new();
    let names = [&a, &b].map(|r| r.0.file_name().unwrap().to_str().unwrap());
    for r in [&a, &b] {
        r.save("catchup.rs", "checkpoint");
        r.save(
            ".arf/specs/delivery.arf",
            "what='Durable event delivery'\nwhy='Catch up missed events after disconnects'\n",
        );
        r.commit();
    }
    let run = |args: &[&str]| {
        let mut opts = vec![
            "--repo",
            a.0.to_str().unwrap(),
            "--repo",
            b.0.to_str().unwrap(),
        ];
        opts.extend(args);
        a.run(&opts)
    };
    let g = run(&[]);
    for name in names {
        assert_eq!(g["nodes"][format!("{name}/spec:delivery")]["project"], name);
    }
    for e in g["edges"].as_array().unwrap() {
        for field in ["source", "target"] {
            assert!(g["nodes"].get(e[field].as_str().unwrap()).is_some());
        }
    }
    let why = run(&["--why", &format!("{}/catchup.rs:1", names[0])]);
    assert_eq!(why["matches"][0]["related"][0]["project"], names[1]);
    assert_eq!(why["matches"][0]["scope"], "changed_together");
    let related = run(&["--related", &format!("{}/delivery", names[0])]);
    assert_eq!(related["matches"][0]["project"], names[1]);
    assert_eq!(related["matches"][0]["suggestion"]["relation"], "suggested");
    assert_eq!(
        run(&["--query", "durable"])["matches"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        run(&["--spec", &format!("{}/delivery", names[0])])["project"],
        names[0]
    );
    for (other, selection) in [(&b, "not-listed/delivery"), (&a, "duplicate/delivery")] {
        let r = Command::new(env!("CARGO_BIN_EXE_cortex"))
            .args(["code", "--repo"])
            .arg(&a.0)
            .arg("--repo")
            .arg(&other.0)
            .args(["--spec", selection])
            .output()
            .unwrap();
        assert!(!r.status.success());
    }
}

impl Repo {
    fn review(&self, args: &[&str]) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_cortex"))
            .current_dir(&self.0)
            .args(["review", "--diff"])
            .args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

#[test]
fn review_tracks_old_lines_and_separates_insertions() {
    let repo = Repo::new();
    repo.save("ignored.txt", "untracked");
    assert_eq!(repo.review(&[])["status"], "clean");
    repo.save(
        "after.rs",
        "prefix\nfirst line\nreplacement\nthird line\nfourth line\nfifth line\n",
    );
    repo.save("new.rs", "new staged content");
    repo.git(&["add", "after.rs", "new.rs"]);
    repo.save(
        "after.rs",
        "prefix\nfirst line\nreplacement\nthird line\nfourth line\n",
    );
    let report = repo.review(&[]);
    assert!(report.get("prompt").is_none());
    assert_eq!(report["files"].as_array().unwrap().len(), 2);
    let file = &report["files"][0];
    assert_eq!(file["anchors"], 2);
    let record = file["matches"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(k, _)| k.contains("/record:"))
        .unwrap()
        .1;
    assert_eq!(record["origin"]["path"], "before.rs");
    assert_eq!(record["origin"]["line"], 2);
    assert_eq!(record["headLine"], 3);
    assert_eq!(record["basis"], "changed");
    assert_eq!(report["files"][1]["new"], true);
    assert_eq!(report["files"][1]["matches"], serde_json::json!({}));
    repo.save(
        "after.rs",
        "prefix\nfirst line\nsecond line\ninsert\nthird line\nfourth line\nfifth line\n",
    );
    repo.save("proof.md", "uncommitted context");
    let one = repo.review(&["--path", "after.rs", "--context", "proof.md", "--preview"]);
    assert_eq!(one["files"].as_array().unwrap().len(), 1);
    assert!(
        one["files"][0]["matches"]
            .as_object()
            .unwrap()
            .values()
            .all(|v| v["basis"] == "adjacent")
    );
    let prompt = one["prompt"].as_str().unwrap();
    assert!(prompt.contains("+insert"));
    assert!(prompt.contains("changed later"));
    assert!(!prompt.contains("uncommitted context"));
    assert!(!prompt.contains("new staged content"));
    assert!(!prompt.contains("touch forbidden"));
    assert!(!repo.0.join("forbidden").exists());
}

#[test]
fn review_uses_only_pinned_peer_tests() {
    let a = Repo::new();
    let b = Repo::new();
    for repo in [&a, &b] {
        let sha = repo.git(&["rev-list", "--max-parents=0", "HEAD"]);
        repo.save(".arf/specs/sync.arf",&format!("what='Durable event delivery'\nwhy='Catch up missed events after disconnects'\n[context]\ncommit='{sha}'\n"));
        repo.commit();
    }
    b.save("tests/real.rs", "uncommitted peer edit");
    a.save("after.rs", "prefix\nfirst line\n");
    let report = a.review(&["--repo", b.0.to_str().unwrap(), "--preview"]);
    assert_eq!(report["related"].as_array().unwrap().len(), 1);
    assert_eq!(report["tests"].as_array().unwrap().len(), 2);
    assert!(
        !report["prompt"]
            .as_str()
            .unwrap()
            .contains("uncommitted peer edit")
    );
}

#[test]
fn review_decision_is_an_explicit_local_draft() {
    let repo = Repo::new();
    repo.save("after.rs", "sensitive patch\n");
    let report = repo.review(&["--preview"]);
    assert!(
        report["prompt"]
            .as_str()
            .unwrap()
            .contains("sensitive patch")
    );
    repo.save("report.json", &report.to_string());
    let draft = |path: &str| {
        Command::new(env!("CARGO_BIN_EXE_cortex"))
            .current_dir(&repo.0)
            .env_clear()
            .args([
                "review-decision",
                "--report",
                "report.json",
                "--path",
                path,
                "--verdict",
                "rejected",
                "--finding",
                "Poll required",
                "--reason",
                "Search refreshes directly",
                "--op",
                "b3e4bb24-a35a-45ee-8ac0-3ed986a91f3d",
            ])
            .output()
            .unwrap()
    };
    let result = draft("after.rs");
    assert!(result.status.success());
    let value: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(value["status"], "draft");
    assert!(!value.to_string().contains("sensitive patch"));
    assert!(
        value["text"]
            .as_str()
            .unwrap()
            .contains("Search refreshes directly")
    );
    assert!(!draft("unrelated.rs").status.success());
    repo.save("report.json",&serde_json::json!({"head":report["head"],"project":"../other","files":[{"path":"after.rs"}]}).to_string());
    assert!(!draft("after.rs").status.success());
}
