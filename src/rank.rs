use std::collections::BTreeSet;
pub fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}
pub fn score(query: &BTreeSet<String>, title: &str, body: &str) -> usize {
    3 * query.intersection(&words(title)).count() + query.intersection(&words(body)).count()
}
#[test]
fn ranking() {
    let q = words("Parcel Oslo, PARCEL");
    assert_eq!(score(&q, "Parcel", "Oslo"), 4);
    assert_eq!(score(&q, "Region", "Parcel"), 1)
}
