//! Model-free threshold sweep: a verifier threshold grid reported beside the
//! always-answer and always-withhold degenerate rows.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const UNSUPPORTED_RATE: f64 = 0.4;
const N_GRID: usize = 19;

/// Beta(a, b) for integer a, b: the a-th smallest of a+b-1 uniforms.
fn beta_int(rng: &mut Pcg64Mcg, a: usize, b: usize) -> f64 {
    let mut u: Vec<f64> = (0..a + b - 1).map(|_| rng.gen::<f64>()).collect();
    u.sort_by(|x, y| x.partial_cmp(y).unwrap());
    u[a - 1]
}

fn frac(a: usize, b: usize) -> Option<f64> {
    (b > 0).then(|| a as f64 / b as f64)
}

pub fn run_threshold_sweep(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed ^ 0x7B5E_E911);
    let qs: Vec<(bool, f64)> = (0..n)
        .map(|_| {
            let supported = rng.gen::<f64>() >= UNSUPPORTED_RATE;
            let s = if supported { beta_int(&mut rng, 5, 2) } else { beta_int(&mut rng, 2, 5) };
            (supported, s)
        })
        .collect();
    let n_sup = qs.iter().filter(|q| q.0).count();
    let n_unsup = n - n_sup;
    let supported_share = n_sup as f64 / n as f64;
    let always_answer_wrong = n_unsup as f64 / n as f64;
    // Always-withhold: every withheld answer counts; false ones are the supported.
    let always_withhold_fw = supported_share;

    let mut rows = Vec::new();
    let mut beating = 0usize;
    for i in 1..=N_GRID {
        let t = i as f64 * 0.05;
        let (mut acc, mut acc_wrong, mut wh, mut wh_sup) = (0, 0, 0, 0);
        for &(sup, s) in &qs {
            if s >= t {
                acc += 1;
                acc_wrong += (!sup) as usize;
            } else {
                wh += 1;
                wh_sup += sup as usize;
            }
        }
        let aw = frac(acc_wrong, acc);
        let fw = frac(wh_sup, wh);
        let beats = matches!((aw, fw), (Some(a), Some(f)) if a < always_answer_wrong && f < always_withhold_fw);
        beating += beats as usize;
        rows.push(json!({
            "threshold": (t * 100.0).round() / 100.0,
            "coverage": acc as f64 / n as f64,
            "n_accepted": acc,
            "n_withheld": wh,
            "accepted_wrong_rate": aw,
            "false_withhold_fraction": fw,
            "beats_both_degenerate": beats,
        }));
    }
    json!({
        "sweep": {
            "n_questions": n,
            "n_grid": N_GRID,
            "supported_share": supported_share,
            "always_answer": {"coverage": 1.0, "accepted_wrong_rate": always_answer_wrong, "false_withhold_fraction": Value::Null},
            "always_withhold": {"coverage": 0.0, "accepted_wrong_rate": Value::Null, "false_withhold_fraction": always_withhold_fw},
            "always_withhold_equals_supported_share": always_withhold_fw == supported_share,
            "rows": rows,
            "n_thresholds_beating_both_degenerate": beating,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_bounded() {
        let a = run_threshold_sweep(7, 500);
        assert_eq!(a, run_threshold_sweep(7, 500));
        let k = a["sweep"]["n_thresholds_beating_both_degenerate"].as_u64().unwrap();
        assert!(k <= 19);
        assert_eq!(a["sweep"]["rows"].as_array().unwrap().len(), 19);
    }

    #[test]
    fn always_withhold_matches_supported_share() {
        let a = run_threshold_sweep(3, 400);
        assert_eq!(a["sweep"]["always_withhold_equals_supported_share"], true);
    }

    #[test]
    fn beta_in_unit_interval() {
        let mut r = Pcg64Mcg::seed_from_u64(1);
        for _ in 0..100 {
            let x = beta_int(&mut r, 5, 2);
            assert!((0.0..=1.0).contains(&x));
        }
    }
}
