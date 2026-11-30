//! Paraphrase sweep: false-withhold rate of the 0.8 token-overlap verifier
//! as a growing fraction of cited-span tokens is replaced by synonyms.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const CLAIM_TOKENS: usize = 8;
const MIN_MATCH: usize = 7; // ceil(0.8 * 8)

/// Grid of replacement probabilities, in hundredths (0.00..=0.50, step 0.05).
pub const GRID_HUNDREDTHS: [u32; 11] = [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50];

fn key(h: u32) -> String {
    format!("p_0_{:02}", h)
}

/// Count of withheld supported claims out of `n` at replacement probability `p`.
fn withheld(rng: &mut Pcg64Mcg, p: f64, n: usize) -> usize {
    (0..n)
        .filter(|_| {
            let matched = (0..CLAIM_TOKENS).filter(|_| !rng.gen_bool(p)).count();
            matched < MIN_MATCH
        })
        .count()
}

/// Exact P(Binomial(8,p) >= 2).
fn analytic(p: f64) -> f64 {
    let q = 1.0 - p;
    1.0 - q.powi(8) - 8.0 * p * q.powi(7)
}

pub fn run_paraphrase(seed: u64, n: usize) -> Value {
    let mut by_p = serde_json::Map::new();
    let mut rates = Vec::new();
    for h in GRID_HUNDREDTHS {
        let p = h as f64 / 100.0;
        // independent stream per grid point so rows do not depend on grid order
        let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(h as u64 * 1_000_003));
        let w = withheld(&mut rng, p, n);
        let rate = w as f64 / n as f64;
        rates.push(rate);
        by_p.insert(
            key(h),
            json!({"p": p, "n": n, "n_withheld": w, "false_withhold_rate": rate, "analytic": analytic(p)}),
        );
    }
    let monotone = rates.windows(2).all(|w| w[1] >= w[0]);
    let crossing = GRID_HUNDREDTHS
        .iter()
        .zip(&rates)
        .find(|(_, r)| **r > 0.5)
        .map(|(h, _)| *h as f64 / 100.0);
    let at = |h: u32| rates[GRID_HUNDREDTHS.iter().position(|x| *x == h).unwrap()];
    json!({
        "paraphrase_sweep": {
            "claim_tokens": CLAIM_TOKENS,
            "min_match_tokens": MIN_MATCH,
            "by_p": by_p,
            "false_withhold_rate_at_p_0_25": at(25),
            "false_withhold_rate_at_p_0_00": at(0),
            "monotone_nondecreasing": monotone,
            "first_grid_p_above_0_5": crossing,
        }
    })
}
