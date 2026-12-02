//! Citation faithfulness: a token-overlap correctness check accepts entailing
//! distractors, so some accepted citations are unfaithful by construction.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};
use std::collections::HashSet;

const CLAIM_TOKENS: usize = 8;
const RETAIN_P: f64 = 0.9;
const THRESHOLD: f64 = 0.8;

fn overlap(claim: &[String], passage: &HashSet<String>) -> f64 {
    claim.iter().filter(|t| passage.contains(*t)).count() as f64 / claim.len() as f64
}

pub fn run_citefaith(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    // kinds: 0 true-source, 1 entailing distractor, 2 irrelevant
    let mut total = [0usize; 3];
    let mut accepted = [0usize; 3];
    for i in 0..n {
        let kind = i % 3;
        let claim: Vec<String> = (0..CLAIM_TOKENS).map(|j| format!("c{i}t{j}")).collect();
        let mut passage: HashSet<String> = HashSet::new();
        match kind {
            0 => passage.extend(claim.iter().cloned()),
            1 => {
                for t in &claim {
                    if rng.gen_bool(RETAIN_P) {
                        passage.insert(t.clone());
                    }
                }
                passage.insert(format!("c{i}filler"));
            }
            _ => {
                for j in 0..CLAIM_TOKENS {
                    passage.insert(format!("u{i}t{j}"));
                }
            }
        }
        total[kind] += 1;
        if overlap(&claim, &passage) >= THRESHOLD {
            accepted[kind] += 1;
        }
    }
    let rate = |k: usize| if total[k] == 0 { 0.0 } else { accepted[k] as f64 / total[k] as f64 };
    let acc_all: usize = accepted.iter().sum();
    let unfaithful = accepted[1] + accepted[2];
    let share = if acc_all == 0 { 0.0 } else { unfaithful as f64 / acc_all as f64 };
    let baseline = if n == 0 { 0.0 } else { (total[1] + total[2]) as f64 / n as f64 };
    json!({ "citations": {
        "n_citations": n,
        "true_source_accept_rate": rate(0),
        "distractor_accept_rate": rate(1),
        "irrelevant_accept_rate": rate(2),
        "accepted": acc_all,
        "correct_but_unfaithful_share": share,
        "mark_all_correct_unfaithful_share": baseline,
    }})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_in_range_and_true_accepted() {
        let v = run_citefaith(7, 2000);
        let c = &v["citations"];
        assert_eq!(c["true_source_accept_rate"].as_f64().unwrap(), 1.0);
        assert_eq!(c["irrelevant_accept_rate"].as_f64().unwrap(), 0.0);
        let s = c["correct_but_unfaithful_share"].as_f64().unwrap();
        assert!((0.40..=0.50).contains(&s));
    }

    #[test]
    fn deterministic() {
        assert_eq!(run_citefaith(7, 300), run_citefaith(7, 300));
    }
}
