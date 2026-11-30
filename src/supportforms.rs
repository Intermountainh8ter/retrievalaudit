//! Model-free support-form fixture: false-withhold and false-accept rates of a
//! single-passage token-overlap verifier (threshold 0.8) by the form the
//! support takes, beside accept-all and withhold-all responders.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};
use std::collections::HashSet;

pub const CLAIM_LEN: usize = 8;
pub const THRESHOLD: f64 = 0.8;
/// Supported classes first, then the unsupported negation class.
pub const CLASSES: [&str; 5] = [
    "exact_quote",
    "paraphrase",
    "numeric_reformat",
    "split_support",
    "negation",
];

/// A claim, the passages offered as evidence, and whether the claim is supported.
pub struct Item {
    pub claim: Vec<String>,
    pub passages: Vec<Vec<String>>,
    pub supported: bool,
}

fn toks(prefix: &str, id: usize) -> Vec<String> {
    (0..CLAIM_LEN).map(|j| format!("{prefix}{id}_{j}")).collect()
}

pub fn build_class(seed: u64, class: usize, n: usize) -> Vec<Item> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(class as u64 * 1_000_003));
    (0..n)
        .map(|i| {
            let claim = toks("w", i);
            let mut p = claim.clone();
            match class {
                0 => Item { claim, passages: vec![p], supported: true },
                1 => {
                    // paraphrase: 1..=3 tokens replaced by synonyms
                    let k = rng.gen_range(1..=3usize);
                    for j in rand_subset(&mut rng, k) {
                        p[j] = format!("syn{i}_{j}");
                    }
                    Item { claim, passages: vec![p], supported: true }
                }
                2 => {
                    // numeric reformatting: exactly one token written differently
                    let j = rng.gen_range(0..CLAIM_LEN);
                    p[j] = format!("fmt{i}_{j}");
                    Item { claim, passages: vec![p], supported: true }
                }
                3 => {
                    // split across two passages at a random point 1..=7
                    let s = rng.gen_range(1..CLAIM_LEN);
                    let a = claim[..s].to_vec();
                    let b = claim[s..].to_vec();
                    Item { claim, passages: vec![a, b], supported: true }
                }
                _ => {
                    // negation: claim verbatim plus a negation token; unsupported
                    p.push("not".to_string());
                    Item { claim, passages: vec![p], supported: false }
                }
            }
        })
        .collect()
}

fn rand_subset(rng: &mut Pcg64Mcg, k: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..CLAIM_LEN).collect();
    for i in 0..k {
        let j = rng.gen_range(i..CLAIM_LEN);
        idx.swap(i, j);
    }
    idx[..k].to_vec()
}

pub fn overlap(claim: &[String], passage: &[String]) -> f64 {
    let set: HashSet<&String> = passage.iter().collect();
    claim.iter().filter(|t| set.contains(t)).count() as f64 / claim.len() as f64
}

/// Verifier accepts if any single passage, checked alone, reaches the threshold.
pub fn accepts(it: &Item) -> bool {
    it.passages.iter().any(|p| overlap(&it.claim, p) >= THRESHOLD)
}

pub fn run_supportforms(seed: u64, n: usize) -> Value {
    let mut fw = serde_json::Map::new();
    let mut fa = serde_json::Map::new();
    let mut per = serde_json::Map::new();
    for (c, name) in CLASSES.iter().enumerate() {
        let items = build_class(seed, c, n);
        let acc = items.iter().filter(|it| accepts(it)).count();
        let supported = items[0].supported;
        if supported {
            let w = n - acc;
            fw.insert(name.to_string(), json!(w as f64 / n as f64));
            per.insert(name.to_string(), json!({"supported": true, "n": n, "n_withheld": w}));
        } else {
            fa.insert(name.to_string(), json!(acc as f64 / n as f64));
            per.insert(name.to_string(), json!({"supported": false, "n": n, "n_accepted": acc}));
        }
    }
    json!({
        "fixture": {"seed": seed, "n_per_class": n, "claim_tokens": CLAIM_LEN, "threshold": THRESHOLD},
        "false_withhold_rate": {
            "by_class": fw,
            "note": "share of supported claims withheld; analytic split_support 5/7",
        },
        "false_accept_rate": {"by_class": fa},
        "counts": per,
        "responders": {
            "accept_all": {"false_withhold_rate": 0.0, "false_accept_rate": 1.0},
            "withhold_all": {"false_withhold_rate": 1.0, "false_accept_rate": 0.0},
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run_supportforms(7, 100), run_supportforms(7, 100));
    }

    #[test]
    fn exact_accepted_negation_accepted() {
        let v = run_supportforms(7, 50);
        assert_eq!(v["false_withhold_rate"]["by_class"]["exact_quote"], 0.0);
        assert_eq!(v["false_accept_rate"]["by_class"]["negation"], 1.0);
    }

    #[test]
    fn split_rate_near_analytic() {
        let r = run_supportforms(7, 2000)["false_withhold_rate"]["by_class"]["split_support"]
            .as_f64()
            .unwrap();
        assert!((r - 5.0 / 7.0).abs() < 0.05);
    }
}
