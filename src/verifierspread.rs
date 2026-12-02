//! Model-free verifier-family spread: three deterministic verifiers (exact span,
//! 0.8 token overlap, weighted overlap at 0.8) over one fixed support-form claim set.

use crate::supportforms::{build_class, overlap, Item, CLASSES, CLAIM_LEN, THRESHOLD};
use serde_json::{json, Value};
use std::collections::HashSet;

/// Stand-in idf weights by claim position (assumption: rarer tokens weigh more).
pub const WEIGHTS: [f64; CLAIM_LEN] = [1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 2.0, 4.0];

pub const FAMILIES: [&str; 3] = ["exact_span", "overlap_0_8", "weighted_overlap_0_8"];

fn exact_span(it: &Item) -> bool {
    it.passages
        .iter()
        .any(|p| p.windows(it.claim.len()).any(|w| w == it.claim.as_slice()))
}

fn weighted(it: &Item) -> bool {
    let total: f64 = WEIGHTS.iter().sum();
    it.passages.iter().any(|p| {
        let set: HashSet<&String> = p.iter().collect();
        let got: f64 = it
            .claim
            .iter()
            .zip(WEIGHTS.iter())
            .filter(|(t, _)| set.contains(t))
            .map(|(_, w)| w)
            .sum();
        got / total >= THRESHOLD
    })
}

/// True when the verifier accepts (finds support).
pub fn accepts(family: usize, it: &Item) -> bool {
    match family {
        0 => exact_span(it),
        1 => it.passages.iter().any(|p| overlap(&it.claim, p) >= THRESHOLD),
        _ => weighted(it),
    }
}

pub fn run_verifierspread(seed: u64, n: usize) -> Value {
    let per = n / CLASSES.len();
    let items: Vec<Item> = (0..CLASSES.len()).flat_map(|c| build_class(seed, c, per)).collect();
    let total = items.len();
    let labels: Vec<Vec<bool>> = (0..3)
        .map(|f| items.iter().map(|it| !accepts(f, it)).collect())
        .collect();
    let rate = |l: &Vec<bool>| l.iter().filter(|&&u| u).count() as f64 / total as f64;
    let agree = |a: usize, b: usize| {
        labels[a].iter().zip(&labels[b]).filter(|(x, y)| x == y).count() as f64 / total as f64
    };
    let mut rates = serde_json::Map::new();
    let mut vals = vec![];
    for (f, name) in FAMILIES.iter().enumerate() {
        let r = rate(&labels[f]);
        vals.push(r);
        rates.insert(format!("{name}_unsupported"), json!(r));
    }
    let max = vals.iter().cloned().fold(f64::MIN, f64::max);
    let min = vals.iter().cloned().fold(f64::MAX, f64::min);
    let lenient = vals[1].min(vals[2]);
    rates.insert("unsupported_spread".into(), json!(max - min));
    rates.insert("exact_minus_most_lenient_other".into(), json!(vals[0] - lenient));
    let true_unsup = items.iter().filter(|it| !it.supported).count() as f64 / total as f64;
    json!({
        "fixture": {"seed": seed, "n_claims": total, "classes": CLASSES, "threshold": THRESHOLD,
                    "weights": WEIGHTS, "true_unsupported_share": true_unsup},
        "rates": rates,
        "agreement_on_unsupported_label": {
            "exact_vs_overlap": agree(0, 1),
            "exact_vs_weighted": agree(0, 2),
            "overlap_vs_weighted": agree(1, 2),
        },
        "note": "same claims for every family; true unsupported share is the negation class only",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run_verifierspread(7, 100), run_verifierspread(7, 100));
    }

    #[test]
    fn exact_span_strictest() {
        let v = run_verifierspread(7, 500);
        let r = &v["rates"];
        assert!(r["exact_span_unsupported"].as_f64().unwrap() >= r["overlap_0_8_unsupported"].as_f64().unwrap());
        assert!((r["exact_span_unsupported"].as_f64().unwrap() - 0.6).abs() < 1e-9);
    }

    #[test]
    fn spread_nonnegative() {
        assert!(run_verifierspread(7, 100)["rates"]["unsupported_spread"].as_f64().unwrap() >= 0.0);
    }
}
