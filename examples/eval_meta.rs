use cortex::{
    activation::Mode,
    discovery::{Discussion, Index},
    html::paragraphs,
    rank::words,
};
use serde_json::{Value, json};
use std::io::{self, BufRead};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut index = Index::new(url::Url::parse("https://meta.discourse.org/")?);
    let mut input = io::stdin().lock().lines();
    let topics = input.next().ok_or("missing snapshot")??;
    let topics: Vec<Discussion> = serde_json::from_str(&topics)?;
    let count = topics.len();
    let mut frequency = std::collections::BTreeMap::<String, usize>::new();
    for topic in &topics {
        let mut terms = words(&topic.title);
        for post in &topic.posts {
            terms.extend(words(&paragraphs(&post.cooked).join(" ")));
        }
        for term in terms {
            *frequency.entry(term).or_default() += 1;
        }
    }
    index.refresh(topics)?;
    for line in input {
        let q = line?;
        let mut result = json!({});
        for (name, mode) in [
            ("lexical", Mode::Lexical),
            ("graph", Mode::Graph),
            ("hybrid", Mode::Hybrid),
            ("explore", Mode::Explore),
            ("selective", Mode::Selective),
        ] {
            let response = index.read(Some((&q, mode, 5, true)))?;
            let hits = response["hits"].as_array().ok_or("missing hits")?;
            result[name] = Value::Array(
                hits.iter()
                    .map(|hit| json!([hit["topicId"], hit["postNumber"]]))
                    .collect(),
            );
        }
        // Protect the first keyword match and let the graph order the remaining slots.
        let mut pinned = result["graph"].as_array().unwrap().clone();
        if let Some(first) = result["lexical"].as_array().unwrap().first() {
            pinned.retain(|pair| pair[0] != first[0]);
            pinned.insert(0, first.clone());
            pinned.truncate(5);
        }
        // Suppress suggestions if every matching term occurs in most topics.
        let distinctive = words(&q)
            .iter()
            .any(|term| frequency.get(term).is_some_and(|n| 2 * n <= count));
        result["guarded"] = if distinctive {
            json!(pinned)
        } else {
            json!([])
        };
        result["pinned"] = json!(pinned);
        println!("{result}");
    }
    Ok(())
}
