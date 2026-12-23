use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Default, Debug, Clone, Copy, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Lexical,
    Graph,
    Hybrid,
    Explore,
    Selective,
}

#[derive(Debug, Default, Serialize)]
pub struct Activation {
    pub seed: f64,
    pub hops: [f64; 2],
    pub incoming: [BTreeMap<u64, f64>; 2],
}
impl Activation {
    pub fn total(&self) -> f64 {
        self.seed + self.hops.iter().sum::<f64>()
    }
}

// Only IDs present in the visible score map can send or receive activation.
pub fn propagate(
    scores: &BTreeMap<u64, usize>,
    edges: &[(u64, u64, f64)],
) -> BTreeMap<u64, Activation> {
    let max = scores.values().copied().max().unwrap_or_default();
    if max == 0 {
        return BTreeMap::new();
    }
    let mut result: BTreeMap<_, _> = scores
        .iter()
        .map(|(&id, &v)| {
            (
                id,
                Activation {
                    seed: v as f64 / max as f64,
                    ..Default::default()
                },
            )
        })
        .collect();
    let mut outgoing = BTreeMap::new();
    let mut allowed = vec![];
    for &(src, dst, w) in edges {
        if w.is_finite() && w > 0.0 && scores.contains_key(&src) && scores.contains_key(&dst) {
            *outgoing.entry(src).or_insert(0.0) += w;
            allowed.push((src, dst, w));
        }
    }
    for round in 0..2 {
        for &(src, dst, w) in &allowed {
            let from = &result[&src];
            let value = if round == 0 {
                from.seed
            } else {
                from.hops[round - 1]
            };
            if value <= 0.0 {
                continue;
            }
            let contribution = 0.4 * value * (w / outgoing[&src]);
            let to = result.get_mut(&dst).expect("visible endpoint");
            to.hops[round] += contribution;
            *to.incoming[round].entry(src).or_default() += contribution;
        }
    }
    result.retain(|_, v| v.total() > 0.0);
    result
}
