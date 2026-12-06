//! Split evidence: false-withhold rate of the 0.8 token-overlap verifier when a
//! supported claim's cited tokens are spread over two retrieved passages.

use crate::bootstrap_mean_ci;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const CLAIM_TOKENS: usize = 8;
const MIN_MATCH: usize = 7; // ceil(0.8 * 8)

/// Exact P(max(X, 8 - X) < 7) for X ~ Binomial(8, 0.5).
fn analytic_per_passage() -> f64 {
    1.0 - 2.0 * (1.0 + 8.0) / 256.0
}

fn row(flags: &[f64], seed: u64) -> Value {
    let rate = flags.iter().sum::<f64>() / flags.len() as f64;
    let (_, lo, hi) = bootstrap_mean_ci(flags, 1000, seed);
    json!({"n": flags.len(), "false_withhold_rate": rate, "ci95_lo": lo, "ci95_hi": hi})
}

pub fn run_split_evidence(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut per = Vec::with_capacity(n);
    let mut joint = Vec::with_capacity(n);
    for _ in 0..n {
        let in_a = (0..CLAIM_TOKENS).filter(|_| rng.gen_bool(0.5)).count();
        let best = in_a.max(CLAIM_TOKENS - in_a);
        per.push(if best < MIN_MATCH { 1.0 } else { 0.0 });
        // concatenation holds every cited token
        joint.push(if CLAIM_TOKENS < MIN_MATCH { 1.0 } else { 0.0 });
    }
    json!({
        "per_type": {
            "split_evidence": {
                "claim_tokens": CLAIM_TOKENS,
                "min_match_tokens": MIN_MATCH,
                "analytic_per_passage": analytic_per_passage(),
                "per_passage": row(&per, seed.wrapping_add(1)),
                "joint_passage": row(&joint, seed.wrapping_add(2)),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_in_range() {
        let a = run_split_evidence(7, 500);
        assert_eq!(a, run_split_evidence(7, 500));
        let r = a["per_type"]["split_evidence"]["per_passage"]["false_withhold_rate"]
            .as_f64()
            .unwrap();
        assert!(r > 0.85 && r < 0.99);
        assert_eq!(a["per_type"]["split_evidence"]["joint_passage"]["false_withhold_rate"], 0.0);
    }

    #[test]
    fn analytic_value() {
        assert!((analytic_per_passage() - 0.9296875).abs() < 1e-12);
    }
}
