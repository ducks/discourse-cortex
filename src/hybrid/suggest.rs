use super::Document;
use std::collections::BTreeMap;

#[derive(serde::Serialize)]
pub(super) struct Suggestion<'a> {
    pub source: u64,
    pub target: u64,
    pub weight: f64,
    terms: Vec<&'a str>,
}

pub(super) fn suggest<'a>(docs: &BTreeMap<u64, &'a Document>) -> Vec<Suggestion<'a>> {
    let mut postings = BTreeMap::<&str, Vec<u64>>::new();
    for (&id, d) in docs {
        for term in d.terms.keys() {
            if (5..=40).contains(&term.len()) && term.chars().all(char::is_alphabetic) {
                postings.entry(term).or_default().push(id);
            }
        }
    }
    let mut pairs = BTreeMap::<u64, BTreeMap<u64, Vec<(usize, &str)>>>::new();
    let max_df = (docs.len() / 10).clamp(2, 8);
    for (term, ids) in postings {
        if ids.len() < 2 || ids.len() > max_df {
            continue;
        }
        for &a in &ids {
            for &b in &ids {
                if a != b {
                    pairs
                        .entry(a)
                        .or_default()
                        .entry(b)
                        .or_default()
                        .push((ids.len(), term));
                }
            }
        }
    }
    let mut result = vec![];
    for (source, row) in pairs {
        let mut candidates = vec![];
        for (target, mut matches) in row {
            if matches.len() < 2 {
                continue;
            }
            matches.sort_unstable();
            matches.truncate(5);
            let weight = matches.iter().map(|(df, _)| 0.1 / (*df as f64)).sum();
            candidates.push(Suggestion {
                source,
                target,
                weight,
                terms: matches.into_iter().map(|(_, t)| t).collect(),
            });
        }
        candidates.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.target.cmp(&b.target)));
        result.extend(candidates.into_iter().take(3));
    }
    result
}

#[test]
fn rare_pairs_only() {
    let make = |s: &str| Document::new(s, std::iter::empty::<&str>());
    let a = make("common voyage satellite");
    let b = make("common voyage satellite");
    let c = make("common voyage");
    let mut docs = BTreeMap::from([(1, &a), (2, &b), (3, &c)]);
    assert!(suggest(&docs).is_empty());
    let d = make("common");
    docs.insert(3, &d);
    let edges = suggest(&docs);
    assert_eq!(edges.len(), 2);
    assert_eq!(edges[0].terms, ["satellite", "voyage"]);
    docs.remove(&2);
    assert!(suggest(&docs).is_empty());
}
