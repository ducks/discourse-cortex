use cortex::investigate::scan;
use serde_json::{Value, json};
fn post(n: u64, u: u64, text: &str) -> Value {
    json!({"number":n,"user":u,"cooked":text,"likes":0,"solved":false})
}
fn topic(id: u64) -> Value {
    json!({"id":id,"title":"Badge notifications","category":1,"tags":["badges"],"posts":[post(1,id,"<p>Duplicate badge notifications appeared.</p>")]})
}
fn inspect(a: Value, b: Value) -> Value {
    scan(serde_json::from_value(json!([a, b])).unwrap()).unwrap()
}
#[test]
fn unseeded_review_cites_opener_and_followup() {
    let mut a = topic(1);
    a["posts"]
        .as_array_mut()
        .unwrap()
        .push(post(3, 1, "<p>Fixed after switching themes.</p>"));
    let result = inspect(a.clone(), topic(2));
    assert_eq!(result, inspect(topic(2), a));
    assert_eq!(result["drafts"].as_array().unwrap().len(), 1);
    assert_eq!(
        result["drafts"][0]["sources"][0]["followup"]["url"],
        "https://meta.discourse.org/t/-/1/3"
    );
}
#[test]
fn exclude_direct_references_in_either_direction() {
    for html in [
        r#"<a href="/t/-/1/2">see</a>"#,
        r#"<aside data-topic="1"></aside>"#,
        r#"<aside data-onebox-src="https://meta.discourse.org/t/1"></aside>"#,
    ] {
        let mut b = topic(2);
        b["posts"].as_array_mut().unwrap().push(post(4, 3, html));
        assert_eq!(inspect(topic(1), b)["excluded"]["already_referenced"], 1);
    }
}
#[test]
fn same_author_and_quoted_text_are_insufficient() {
    let mut b = topic(2);
    b["posts"][0]["user"] = json!(1);
    assert_eq!(
        inspect(topic(1), b.clone())["excluded"]["same_or_unknown_author"],
        1
    );
    b["posts"][0] = post(
        1,
        2,
        "<blockquote><p>Duplicate badge notifications</p></blockquote>",
    );
    assert_eq!(inspect(topic(1), b)["excluded"]["missing_body_support"], 1);
}
