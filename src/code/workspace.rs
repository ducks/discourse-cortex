use super::{Args, Error, Result, Value, json, rank};
use std::collections::{BTreeMap, BTreeSet};

struct Document<'a> {
    key: &'a str,
    project: &'a str,
    title: BTreeSet<String>,
    terms: BTreeSet<String>,
}

// A suggestion needs shared vocabulary from an action or rationale, not just boilerplate.
fn suggestions(nodes: &BTreeMap<String, Value>) -> Vec<Value> {
    let mut docs = vec![];
    let mut counts = BTreeMap::<String, usize>::new();
    for (key, node) in nodes {
        let Some(m) = node.get("metadata") else {
            continue;
        };
        let title = rank::words(&format!("{} {}", m["what"], m["why"]));
        let mut terms = rank::words(m["how"].as_str().unwrap_or(""));
        terms.extend(title.iter().cloned());
        terms.retain(|w| {
            w.chars().count() >= 4
                && w.chars().all(char::is_alphabetic)
                && !matches!(
                    w.as_str(),
                    "that"
                        | "this"
                        | "those"
                        | "then"
                        | "after"
                        | "before"
                        | "when"
                        | "where"
                        | "while"
                        | "into"
                        | "with"
                        | "from"
                        | "their"
                        | "they"
                        | "does"
                        | "should"
                        | "must"
                        | "cannot"
                        | "keep"
                        | "only"
                        | "same"
                        | "need"
                        | "during"
                        | "through"
                        | "each"
                        | "other"
                        | "which"
                        | "than"
                        | "have"
                        | "without"
                        | "also"
                        | "will"
                        | "some"
                        | "more"
                        | "both"
                        | "instead"
                        | "ensure"
                )
        });
        for w in &terms {
            *counts.entry(w.clone()).or_default() += 1
        }
        docs.push(Document {
            key,
            project: node["project"].as_str().unwrap(),
            title,
            terms,
        });
    }
    let n = docs.len();
    let mut ranked = vec![];
    for (i, a) in docs.iter().enumerate() {
        for b in &docs[i + 1..] {
            if a.project == b.project {
                continue;
            }
            let mut common: Vec<_> = a
                .terms
                .intersection(&b.terms)
                .filter(|w| counts[*w] <= (n / 10).max(2))
                .collect();
            let shared_intent = common
                .iter()
                .filter(|w| a.title.contains(**w) && b.title.contains(**w))
                .count();
            if shared_intent == 0 || common.len() < 3 || (common.len() == 3 && shared_intent < 2) {
                continue;
            }
            common.sort_by_key(|w| counts[*w]);
            let score = common
                .iter()
                .map(|w| {
                    let idf = ((n as f64 + 1.) / counts[*w] as f64).ln();
                    idf * (1. + f64::from(a.title.contains(*w)) + f64::from(b.title.contains(*w)))
                })
                .sum::<f64>()
                / ((a.terms.len() * b.terms.len()) as f64).sqrt();
            common.truncate(8);
            ranked.push((score, a.key, b.key, common));
        }
    }
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut degree = BTreeMap::<&str, usize>::new();
    let mut edges = vec![];
    for (score, a, b, terms) in ranked {
        if degree.get(a).copied().unwrap_or(0) >= 3 || degree.get(b).copied().unwrap_or(0) >= 3 {
            continue;
        }
        *degree.entry(a).or_default() += 1;
        *degree.entry(b).or_default() += 1;
        edges.push(
            json!({"source":a,"target":b,"relation":"suggested","terms":terms,"score":score}),
        );
    }
    edges
}

pub(super) fn run(args: Args) -> Result<Value> {
    let mut roots = BTreeMap::new();
    for path in args.repo {
        let path = path.canonicalize().map_err(|_| Error::Invalid)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(Error::Invalid)?
            .to_owned();
        if roots.insert(name, path).is_some() {
            return Err(Error::Validation("repository names must be unique".into()));
        }
    }
    let lookup = args
        .why
        .as_ref()
        .or(args.spec.as_ref())
        .map(|v| v.split_once('/').ok_or(Error::Invalid))
        .transpose()?;
    if lookup.is_some_and(|(project, _)| !roots.contains_key(project)) {
        return Err(Error::Denied);
    }
    let mut local_result = None;
    let mut projects = BTreeMap::new();
    let mut nodes = BTreeMap::new();
    let mut edges = vec![];
    let mut issues = vec![];
    let mut hits = vec![];
    for (project, root) in roots {
        let selected = lookup
            .filter(|(name, _)| *name == project)
            .map(|(_, s)| s.to_string());
        let mut g = super::single(
            Args {
                repo: vec![root],
                query: args.query.clone(),
                spec: args.spec.as_ref().and(selected.clone()),
                why: args.why.as_ref().and(selected.clone()),
                related: None,
            },
            selected.is_some(),
        )?;
        projects.insert(
            project.clone(),
            json!({"head":g["head"],"arf":g["arf"],"layout":g["layout"]}),
        );
        for issue in g["issues"].as_array().unwrap() {
            issues.push(format!("{project} {}", issue.as_str().unwrap()));
        }
        if args.query.is_some() {
            for mut hit in g["matches"].as_array_mut().unwrap().drain(..) {
                hit["project"] = json!(project);
                hits.push(hit)
            }
            continue;
        }
        if selected.is_some() {
            let mut local = json!({"project":project});
            for k in ["head", "arf", "layout", "matches", "origin", "location"] {
                if let Some(v) = g.get_mut(k) {
                    local[k] = v.take();
                }
            }
            local_result = Some(local)
        }
        for (id, mut node) in std::mem::take(g["nodes"].as_object_mut().unwrap()) {
            node["project"] = json!(project);
            nodes.insert(format!("{project}/{id}"), node);
        }
        for mut e in g["edges"].as_array_mut().unwrap().drain(..) {
            for k in ["source", "target"] {
                e[k] = json!(format!("{project}/{}", e[k].as_str().unwrap()))
            }
            edges.push(e)
        }
    }
    let mut out = json!({"projects":projects,"issues":issues});
    if args.query.is_some() {
        hits.sort_by_key(|h| std::cmp::Reverse(h["score"].as_u64()));
        out["matches"] = json!(hits);
        return Ok(out);
    }
    let inferred = suggestions(&nodes);
    let neighbors = |key: &str| {
        let mut matches = vec![];
        for edge in &inferred {
            let other = if edge["source"] == key {
                &edge["target"]
            } else if edge["target"] == key {
                &edge["source"]
            } else {
                continue;
            };
            let mut hit = nodes[other.as_str().unwrap()].clone();
            hit["suggestion"] = edge.clone();
            matches.push(hit)
        }
        json!(matches)
    };
    if let Some(mut local) = local_result {
        let project = local["project"].as_str().unwrap().to_owned();
        for hit in local["matches"].as_array_mut().unwrap() {
            let key = format!("{project}/{}", hit["key"].as_str().unwrap());
            hit["key"] = json!(key);
            hit["related"] = neighbors(&key);
        }
        local["projects"] = out["projects"].take();
        local["issues"] = out["issues"].take();
        return Ok(local);
    }
    if let Some(value) = args.related {
        let (project, local) = value.split_once('/').ok_or(Error::Invalid)?;
        let key = format!("{project}/spec:{local}");
        out["source"] = nodes.get(&key).ok_or(Error::Invalid)?.clone();
        out["matches"] = neighbors(&key);
        return Ok(out);
    }
    edges.extend(inferred);
    out["edges"] = json!(edges);
    out["nodes"] = json!(nodes);
    Ok(out)
}
