use cortex::activation::propagate;
use std::collections::BTreeMap;
#[test]
fn plan_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
    let mut count = 0;
    for case in cases.iter().filter(|c| c["given"].is_object()) {
        let expected: Vec<f64> = serde_json::from_value(case["expect"]["scores"].clone()).unwrap();
        let edges: Vec<(u64, u64, f64)> =
            serde_json::from_value(case["given"]["edges"].clone()).unwrap();
        let scores = (1..=expected.len() as u64)
            .map(|id| {
                (
                    id,
                    if id == case["given"]["seed"].as_u64().unwrap() {
                        7
                    } else {
                        0
                    },
                )
            })
            .collect();
        let activation = propagate(&scores, &edges);
        for (i, want) in expected.iter().enumerate() {
            assert!((activation[&(i as u64 + 1)].total() - want).abs() < 1e-6)
        }
        count += 1
    }
    assert_eq!(count, 3)
}
#[test]
fn no_seed_or_hidden_intermediate() {
    let edges = [(1, 2, 1.), (2, 3, 1.), (1, 4, 1.)];
    assert!(propagate(&BTreeMap::from([(1, 0), (2, 0)]), &edges).is_empty());
    let scores = propagate(&BTreeMap::from([(1, 4), (3, 0), (4, 0)]), &edges);
    assert_eq!(scores.len(), 2);
    assert_eq!(scores[&4].incoming[0], BTreeMap::from([(1, 0.4)]));
    assert!(scores[&4].incoming[1].is_empty());
}
#[test]
fn only_two_rounds() {
    let scores = propagate(
        &BTreeMap::from([(1, 2), (2, 0), (3, 0), (4, 0)]),
        &[(1, 2, 1.), (2, 3, 1.), (3, 4, 1.)],
    );
    assert!(!scores.contains_key(&4));
    assert!((scores[&3].incoming[1][&2] - 0.16).abs() < 1e-6);
}
