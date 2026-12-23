use cortex::{activation::Mode, discovery::project};
use serde_json::{Value, json};
use url::Url;

fn topic(id: u64, cooked: &str) -> Value {
    json!({"id":id,"title":format!("Thread {id}"),"category":3,"tags":[],"posts":[
 {"number":1,"user":1,"cooked":cooked,"likes":2,"solved":false},
 {"number":2,"user":2,"cooked":"<p>Second reply</p>","likes":0,"solved":true}]})
}
fn graph(topics: Vec<Value>) -> Value {
    project(
        &Url::parse("https://example.org/forum/").unwrap(),
        serde_json::from_value(json!(topics)).unwrap(),
        None,
    )
    .unwrap()
}
#[test]
fn only_visible_same_forum_references() {
    let a = topic(
        1,
        r#"<a href="/forum/t/2/7">link</a><aside class="quote" data-topic="2"><a href="/forum/t/-/3">nested</a></aside>
 <a href="https://elsewhere.org/forum/t/-/3">external</a><a href="/t/-/3">outside</a>
 <a href="/forum/t/-/4">absent</a><a href="/forum/t/-/1">self</a>"#,
    );
    let g = graph(vec![a, topic(2, ""), topic(3, "")]);
    assert_eq!(g["edges"].as_array().unwrap().len(), 1);
    assert_eq!(g["edges"][0]["relation"], "quotes");
    assert_eq!(g["edges"][0]["target"], 2);
    assert_eq!(g["edges"][0]["postNumber"], 1);
}
#[test]
fn shared_people_and_category_need_another_signal() {
    let mut topics: Vec<_> = (1..=6).map(|i| topic(i, "")).collect();
    assert_eq!(graph(topics.clone())["edges"], json!([]));
    for t in &mut topics {
        t["tags"] = json!(["infra"]);
    }
    let g = graph(topics);
    assert_eq!(g["edges"].as_array().unwrap().len(), 18);
    assert_eq!(g["edges"][0]["relation"], "similar");
    assert_eq!(g["edges"][0]["reasons"][0], "Shared tags: infra");
}
#[test]
fn unmarked_links_extend_recall_and_accepted_reply_breaks_ties() {
    let topics = json!([
        topic(1, r#"<p>Launch <a href="/t/2/1">notes</a></p>"#),
        topic(2, "<p>Other</p>")
    ]);
    let result = project(
        &Url::parse("https://example.org/").unwrap(),
        serde_json::from_value(topics).unwrap(),
        Some(("launch", Mode::Graph, 5, true)),
    )
    .unwrap();
    assert_eq!(result["hits"][0]["postNumber"], 1);
    assert_eq!(result["hits"][1]["postNumber"], 2);
    assert_eq!(result["hits"][1]["components"]["lexical"], 0);
}

#[test]
fn refresh_reuses_unchanged_topics_and_drops_stale_content() {
    let base = Url::parse("https://example.org/").unwrap();
    let mut index = cortex::discovery::Index::new(base.clone());
    let a = topic(1, r#"<p>Launch <a href="/t/2">details</a></p>"#);
    let b = topic(2, "<p>Helsinki</p>");
    let edited = topic(2, "<p>Oslo</p>");
    let mut tagged: Vec<_> = (3..=8).map(|i| topic(i, "<p>Oslo</p>")).collect();
    for item in &mut tagged {
        item["tags"] = json!(["shared"]);
    }
    let all = json!(tagged);
    tagged[1]["tags"] = json!(["elsewhere"]);
    for (data, changed) in [
        (json!([a, b]), 2),
        (json!([b, a]), 0),
        (json!([a, edited]), 1),
        (json!([a]), 0),
        (json!([]), 0),
        (json!([b]), 1),
        (all, 6),
        (json!(tagged), 1),
        (json!(&tagged[1..]), 0),
    ] {
        let topics: Vec<cortex::discovery::Discussion> = serde_json::from_value(data).unwrap();
        assert_eq!(index.refresh(topics.clone()).unwrap(), changed);
        for search in [
            None,
            Some(("Launch", Mode::Graph, 10, true)),
            Some(("Helsinki", Mode::Lexical, 5, false)),
            Some(("Oslo", Mode::Graph, 10, true)),
        ] {
            assert_eq!(
                index.read(search).unwrap(),
                project(&base, topics.clone(), search).unwrap()
            );
        }
    }
    assert!(
        index
            .refresh(serde_json::from_value(json!([b, b])).unwrap())
            .is_err()
    );
    assert_eq!(index.read(None).unwrap()["nodes"], json!([]));
}

#[test]
fn larger_offline_samples_remain_bounded() {
    let mut index =
        cortex::discovery::Index::new(Url::parse("https://meta.discourse.org/").unwrap());
    let topics: Vec<_> = (1..=251)
        .map(|i| topic(i, "<p>Public discussion</p>"))
        .collect();
    assert_eq!(
        index
            .refresh(serde_json::from_value(json!(&topics[..250])).unwrap())
            .unwrap(),
        250
    );
    assert!(
        index
            .refresh(serde_json::from_value(json!(topics)).unwrap())
            .is_err()
    );
}
