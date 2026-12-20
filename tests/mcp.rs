use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};
fn session(write: bool, calls: Vec<Value>) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cortex-mcp"))
        .env("CORTEX_WRITE", if write { "1" } else { "0" })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    writeln!(input,"{}",json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}})).unwrap();
    writeln!(
        input,
        "{}",
        json!({"jsonrpc":"2.0","method":"notifications/initialized"})
    )
    .unwrap();
    writeln!(
        input,
        "{}",
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})
    )
    .unwrap();
    for (i, args) in calls.iter().enumerate() {
        writeln!(
            input,
            "{}",
            json!({"jsonrpc":"2.0","id":i+3,"method":"tools/call","params":args})
        )
        .unwrap();
    }
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let replies: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let v: Value = serde_json::from_str(line).unwrap();
            assert_eq!(v["id"], i + 1);
            assert_eq!(v["jsonrpc"], "2.0");
            v["result"].clone()
        })
        .collect();
    assert_eq!(replies.len(), calls.len() + 2);
    assert_eq!(replies[0]["serverInfo"]["name"], "discourse-cortex");
    replies
}
fn result(v: &Value) -> Value {
    assert_ne!(v["isError"], true, "{v}");
    serde_json::from_str(v["content"][0]["text"].as_str().unwrap()).unwrap()
}
#[test]
#[ignore = "writes to disposable site via make live-mcp"]
fn independent_clients() {
    assert_eq!(
        std::env::var("CORTEX_BASE_URL").unwrap(),
        "http://127.0.0.1:4591/"
    );
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let key = format!("probe{n}");
    let write = json!({"name":"remember","arguments":{"title":format!("Process restart {key}"),"text":format!("Stored evidence {key}"),"source":"Cold start test","op":uuid::Uuid::from_u128(n).to_string()}});
    let a = session(true, vec![write.clone()]);
    assert_eq!(a[1]["tools"].as_array().unwrap().len(), 4);
    let receipt = result(&a[2]);
    let read = json!({"name":"recall","arguments":{"query":key}});
    let b = session(
        false,
        vec![
            read.clone(),
            write,
            json!({"name":"recall","arguments":{"query":key,"identity":1}}),
            json!({"name":"correct","arguments":{}}),
        ],
    );
    assert_eq!(b[1]["tools"].as_array().unwrap().len(), 1);
    assert_eq!(b[1]["tools"][0]["name"], "recall");
    assert_eq!(result(&b[2])["hits"][0]["postId"], receipt["postId"]);
    for v in &b[3..] {
        assert_eq!(v["isError"], true)
    }
    let c = session(
        true,
        vec![
            json!({"name":"correct","arguments":{"topic":receipt["topicId"],"base":1,"text":format!("Updated evidence {key}"),"op":uuid::Uuid::from_u128(n+1).to_string()}}),
        ],
    );
    let revised = result(&c[2]);
    assert_eq!(revised["postNumber"], 2);
    assert_eq!(
        result(&session(false, vec![read])[2])["hits"][0]["postId"],
        revised["postId"]
    )
}
