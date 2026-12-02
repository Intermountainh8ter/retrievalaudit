//! Model-free system ranking: two synthetic RAG systems (different support-form mixes)
//! scored by the three verifier families; does the ordering by unsupported rate flip?

use crate::supportforms::{build_class, Item, CLASSES};
use crate::verifierspread::{accepts, FAMILIES};
use serde_json::{json, Value};

/// (name, shares per class in CLASSES order: exact, paraphrase, numeric, split, negation)
pub const SYSTEMS: [(&str, [f64; 5]); 2] = [
    ("a", [0.7, 0.0, 0.0, 0.0, 0.3]),
    ("b", [0.2, 0.6, 0.0, 0.0, 0.2]),
];

fn build(seed: u64, shares: &[f64; 5], n: usize) -> Vec<Item> {
    (0..CLASSES.len())
        .flat_map(|c| build_class(seed, c, (shares[c] * n as f64).round() as usize))
        .collect()
}

pub fn run_systemrank(seed: u64, n: usize) -> Value {
    let mut sys = serde_json::Map::new();
    let mut rates = [[0.0f64; 3]; 2];
    let mut truth = [0.0f64; 2];
    for (s, (name, shares)) in SYSTEMS.iter().enumerate() {
        let items = build(seed, shares, n);
        let total = items.len() as f64;
        let mut m = serde_json::Map::new();
        for (f, fam) in FAMILIES.iter().enumerate() {
            let r = items.iter().filter(|it| !accepts(f, it)).count() as f64 / total;
            rates[s][f] = r;
            m.insert(format!("{fam}_unsupported"), json!(r));
        }
        truth[s] = items.iter().filter(|it| !it.supported).count() as f64 / total;
        m.insert("true_unsupported_share".into(), json!(truth[s]));
        m.insert("n_claims".into(), json!(items.len()));
        sys.insert(name.to_string(), Value::Object(m));
    }
    let mut ranking = serde_json::Map::new();
    let mut flips = 0;
    for (f, fam) in FAMILIES.iter().enumerate() {
        let gap = rates[1][f] - rates[0][f];
        ranking.insert(format!("{fam}_gap_b_minus_a"), json!(gap));
        ranking.insert(format!("{fam}_orders_a_better"), json!(gap > 0.0));
    }
    ranking.insert("exact_span_gap_b_minus_a".into(), json!(rates[1][0] - rates[0][0]));
    let true_gap = truth[1] - truth[0];
    for f in 0..3 {
        let g = rates[1][f] - rates[0][f];
        if g * true_gap < 0.0 {
            flips += 1;
        }
    }
    ranking.insert("true_gap_b_minus_a".into(), json!(true_gap));
    ranking.insert("families_disagreeing_with_truth".into(), json!(flips));
    json!({
        "fixture": {"seed": seed, "n_per_system": n, "classes": CLASSES,
                    "shares": {"a": SYSTEMS[0].1, "b": SYSTEMS[1].1}},
        "systems": sys,
        "ranking": ranking,
        "note": "negation items quote the claim verbatim plus a negation token, so exact-span accepts them",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run_systemrank(7, 100), run_systemrank(7, 100));
    }

    #[test]
    fn true_gap_is_minus_point_one() {
        let v = run_systemrank(7, 1000);
        assert!((v["ranking"]["true_gap_b_minus_a"].as_f64().unwrap() + 0.1).abs() < 1e-9);
    }

    #[test]
    fn exact_gap_present() {
        let v = run_systemrank(7, 1000);
        assert!(v["ranking"]["exact_span_gap_b_minus_a"].as_f64().is_some());
    }
}
