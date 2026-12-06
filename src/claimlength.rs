//! Claim-length sweep: false-withhold rate of the 0.8 token-overlap verifier
//! at a fixed per-token replacement probability as the cited span grows.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

pub const LENGTHS: [usize; 5] = [4, 8, 16, 32, 64];
pub const P_REPLACE: f64 = 0.10;

/// Smallest matched-token count that passes overlap >= 0.8 (integer arithmetic).
fn min_match(len: usize) -> usize {
    (4 * len + 4) / 5
}

/// Exact P(overlap < 0.8) = P(Binomial(len, p) > len - min_match).
fn analytic(len: usize, p: f64) -> f64 {
    let max_changed = len - min_match(len);
    let q = 1.0 - p;
    let mut pmf = q.powi(len as i32);
    let mut cdf = pmf;
    for k in 0..max_changed {
        pmf *= (len - k) as f64 / (k + 1) as f64 * p / q;
        cdf += pmf;
    }
    1.0 - cdf
}

fn withheld(rng: &mut Pcg64Mcg, len: usize, p: f64, n: usize) -> usize {
    let need = min_match(len);
    (0..n)
        .filter(|_| (0..len).filter(|_| !rng.gen_bool(p)).count() < need)
        .count()
}

pub fn run_claim_length(seed: u64, n: usize) -> Value {
    let mut by_len = serde_json::Map::new();
    let mut rates = Vec::new();
    for len in LENGTHS {
        let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(len as u64 * 1_000_003));
        let w = withheld(&mut rng, len, P_REPLACE, n);
        let rate = w as f64 / n as f64;
        rates.push(rate);
        by_len.insert(
            format!("l{len}"),
            json!({"tokens": len, "min_match_tokens": min_match(len), "n": n, "n_withheld": w,
                   "false_withhold_rate": rate, "analytic": analytic(len, P_REPLACE)}),
        );
    }
    let strictly_decreasing = rates.windows(2).all(|w| w[1] < w[0]);
    json!({
        "claim_length": {
            "p_replace": P_REPLACE,
            "by_length": by_len,
            "strictly_decreasing_in_length": strictly_decreasing,
        }
    })
}
