mod suggest;
use crate::activation::{Mode, propagate};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Document {
    terms: BTreeMap<String, usize>,
    len: usize,
}
impl Document {
    pub fn new(title: &str, bodies: impl Iterator<Item = impl AsRef<str>>) -> Self {
        let mut d = Self::default();
        d.add(title, 3);
        for body in bodies {
            d.add(body.as_ref(), 1);
        }
        d
    }
    fn add(&mut self, text: &str, weight: usize) {
        for word in text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
        {
            *self.terms.entry(word.to_lowercase()).or_default() += weight;
            self.len += weight;
        }
    }
}

type Scores = BTreeMap<u64, f64>;
type Edge = (u64, u64, f64);
fn bm25(docs: &BTreeMap<u64, &Document>, q: &BTreeSet<String>) -> Scores {
    let n = docs.len() as f64;
    let avg = docs.values().map(|d| d.len).sum::<usize>() as f64 / n.max(1.);
    let mut scores: Scores = docs.keys().map(|&id| (id, 0.)).collect();
    for term in q {
        let df = docs.values().filter(|d| d.terms.contains_key(term)).count() as f64;
        let idf = ((n + 1.) / (df + 0.5)).ln();
        for (&id, d) in docs {
            if let Some(&freq) = d.terms.get(term) {
                let tf = freq as f64;
                *scores.get_mut(&id).unwrap() +=
                    idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * d.len as f64 / avg));
            }
        }
    }
    scores
}
fn walk(scores: &Scores, edges: &[Edge]) -> Scores {
    let total = scores.values().sum::<f64>();
    let seed: Scores = scores.iter().map(|(&id, v)| (id, v / total)).collect();
    let mut out = Scores::new();
    for &(s, _, w) in edges {
        *out.entry(s).or_default() += w;
    }
    let mut state = seed.clone();
    for _ in 0..40 {
        let dangling: f64 = state
            .iter()
            .filter(|(id, _)| !out.contains_key(id))
            .map(|(_, p)| p)
            .sum();
        let mut next: Scores = seed
            .iter()
            .map(|(&id, p)| (id, p * (0.35 + 0.65 * dangling)))
            .collect();
        for &(s, t, w) in edges {
            *next.get_mut(&t).unwrap() += 0.65 * state[&s] * w / out[&s];
        }
        let delta: f64 = next.iter().map(|(id, p)| (p - state[id]).abs()).sum();
        state = next;
        if delta < 1e-9 {
            break;
        }
    }
    state
}
// Missing terms count against coverage. Very common words provide little evidence.
fn supported(docs: &BTreeMap<u64, &Document>, q: &BTreeSet<String>) -> bool {
    let terms: Vec<_> = q
        .iter()
        .filter(|t| t.chars().count() > 2)
        .filter(|t| docs.values().filter(|d| d.terms.contains_key(*t)).count() * 3 <= docs.len())
        .collect();
    !terms.is_empty()
        && docs.values().any(|d| {
            let matched = terms.iter().filter(|t| d.terms.contains_key(**t)).count();
            matched * 2 > terms.len()
        })
}
#[test]
fn missing_terms_and_weak_overlap() {
    let a = Document::new("shared edits forum", std::iter::empty::<&str>());
    let b = Document::new("forum", std::iter::empty::<&str>());
    let docs = BTreeMap::from([(1, &a), (2, &b), (3, &b)]);
    for q in ["forum", "shared imaginary", "missing", "an"] {
        assert!(!supported(&docs, &crate::rank::words(q)));
    }
    assert!(supported(
        &docs,
        &crate::rank::words("forum shared edits typo")
    ));
}
pub(crate) fn rank(
    docs: BTreeMap<u64, &Document>,
    q: &BTreeSet<String>,
    edges: &[Edge],
    mode: Mode,
) -> BTreeMap<u64, (f64, Value)> {
    let explore = matches!(mode, Mode::Explore);
    if matches!(mode, Mode::Selective) && !supported(&docs, q) {
        return BTreeMap::new();
    }
    let scores = bm25(&docs, q);
    let peak = scores.values().copied().fold(0., f64::max);
    if peak == 0. {
        return BTreeMap::new();
    }
    let mut allowed: Vec<_> = edges
        .iter()
        .copied()
        .filter(|(a, b, w)| {
            docs.contains_key(a) && docs.contains_key(b) && w.is_finite() && *w > 0.
        })
        .collect();
    let suggestions = if explore {
        suggest::suggest(&docs)
    } else {
        vec![]
    };
    allowed.extend(suggestions.iter().map(|e| (e.source, e.target, e.weight)));
    // Keep residual mass at the source so one weak neighbor cannot receive a full vote.
    let mut outgoing = Scores::new();
    for &(source, _, weight) in &allowed {
        *outgoing.entry(source).or_default() += weight;
    }
    allowed.extend(
        outgoing
            .into_iter()
            .filter(|(_, w)| *w < 1.)
            .map(|(id, w)| (id, id, 1. - w)),
    );
    let page = walk(&scores, &allowed);
    let max_page = page.values().copied().fold(0., f64::max);
    let seeds = scores
        .iter()
        .map(|(&id, s)| (id, (s / peak * 1_000_000.).round() as usize))
        .collect();
    let trace = propagate(&seeds, &allowed);
    let max_activation = trace.values().map(|a| a.total()).fold(0., f64::max);
    let mut result = BTreeMap::new();
    for (id, b) in scores {
        let bm = b / peak;
        let activation = trace.get(&id).map_or(0., |a| a.total()) / max_activation;
        let pagerank = page[&id] / max_page;
        let score = 0.6 * bm + 0.25 * activation + 0.15 * pagerank;
        if score > 0. {
            let mut components = json!({"bm25":bm,"activation":activation,"pagerank":pagerank});
            if explore {
                components["suggestions"] = json!(
                    suggestions
                        .iter()
                        .filter(|e| e.target == id && page[&e.source] > 0.)
                        .collect::<Vec<_>>()
                );
            }
            result.insert(id, (score, components));
        }
    }
    result
}

#[test]
fn beyond_two_hops_and_visible_only() {
    let a = Document::new("seed", std::iter::empty::<&str>());
    let b = Document::default();
    let docs = BTreeMap::from([(1, &a), (2, &b), (3, &b), (4, &b)]);
    let edges = [(1, 2, 1.), (2, 3, 1.), (3, 4, 1.), (2, 99, 9.), (4, 1, 1.)];
    assert!(
        rank(
            docs.clone(),
            &crate::rank::words("missing"),
            &edges,
            Mode::Hybrid
        )
        .is_empty()
    );
    let score = |w| {
        rank(
            docs.clone(),
            &crate::rank::words("seed"),
            &[(1, 2, w)],
            Mode::Hybrid,
        )[&2]
            .0
    };
    assert!(score(0.1) < score(0.2) && score(0.2) < score(1.));
    let r = rank(docs, &crate::rank::words("seed"), &edges, Mode::Hybrid);
    assert_eq!(r.len(), 4);
    assert_eq!(r[&4].1["activation"], 0.);
    assert!(r[&4].0 > 0. && r[&1].0 > r[&2].0);
}
