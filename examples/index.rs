// Compare identical query batches with and without a reusable index.
use cortex::{
    activation::Mode,
    discovery::{Discussion, Index, project},
};
use std::time::Instant;
fn main() {
    let bytes = std::fs::read(std::env::args().nth(1).expect("sample path")).unwrap();
    let topics: Vec<Discussion> = serde_json::from_slice(&bytes).unwrap();
    let base = url::Url::parse("https://meta.discourse.org/").unwrap();
    let mut index = Index::new(base.clone());
    index.refresh(topics.clone()).unwrap();
    let mut cold = vec![];
    let mut warm = vec![];
    for _ in 0..5 {
        for query in ["crawlers", "pagination", "translation", "plugin", "spam"] {
            let search = Some((query, Mode::Graph, 10, true));
            let snapshot = topics.clone();
            let start = Instant::now();
            let expected = project(&base, snapshot, search).unwrap();
            cold.push(start.elapsed());
            let snapshot = topics.clone();
            let start = Instant::now();
            assert_eq!(index.refresh(snapshot).unwrap(), 0);
            let result = index.read(search).unwrap();
            warm.push(start.elapsed());
            assert_eq!(result, expected);
        }
    }
    cold.sort();
    warm.sort();
    println!(
        "{} queries, medians with fresh build {:?}, with reuse {:?}",
        cold.len(),
        cold[cold.len() / 2],
        warm[warm.len() / 2]
    );
}
