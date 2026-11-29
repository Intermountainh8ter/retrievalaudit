//! Model-free abstention-flip sweep: the unlabeled share of relevant items
//! against label accuracy of always-abstain, never-abstain and a threshold
//! responder.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const ANSWERABLE_RATE: f64 = 0.6;
const THRESHOLD: f64 = 0.5;
const N_GRID: usize = 20;

/// Beta(a, b) for integer a, b: the a-th smallest of a+b-1 uniforms.
fn beta_int(rng: &mut Pcg64Mcg, a: usize, b: usize) -> f64 {
    let mut u: Vec<f64> = (0..a + b - 1).map(|_| rng.gen::<f64>()).collect();
    u.sort_by(|x, y| x.partial_cmp(y).unwrap());
    u[a - 1]
}

pub fn run_abstention_flip(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed ^ 0x0AB5_7A1F);
    // (answerable, verifier score, uniform draw deciding whether the relevant item is judged)
    let qs: Vec<(bool, f64, f64)> = (0..n)
        .map(|_| {
            let ans = rng.gen::<f64>() < ANSWERABLE_RATE;
            let s = if ans { beta_int(&mut rng, 5, 2) } else { beta_int(&mut rng, 2, 5) };
            (ans, s, rng.gen::<f64>())
        })
        .collect();
    let mut rows = Vec::new();
    let mut flip: Option<f64> = None;
    let mut never_below_threshold = true;
    for i in 0..N_GRID {
        let u = ((i as f64 * 0.05) * 100.0).round() / 100.0;
        let (mut abs_ok, mut never_ok, mut thr_ok) = (0usize, 0usize, 0usize);
        for &(ans, s, d) in &qs {
            // Should-abstain label unless the (single) relevant item is judged.
            let judged = ans && d >= u;
            let label_abstain = !judged;
            abs_ok += label_abstain as usize;
            never_ok += (!label_abstain) as usize;
            let answers = s >= THRESHOLD;
            thr_ok += (answers != label_abstain) as usize;
        }
        let nf = n as f64;
        let (a, nv, t) = (abs_ok as f64 / nf, never_ok as f64 / nf, thr_ok as f64 / nf);
        if flip.is_none() && a > t {
            flip = Some(u);
        }
        if nv >= t {
            never_below_threshold = false;
        }
        rows.push(json!({
            "unlabeled_share": u,
            "always_abstain_accuracy": a,
            "never_abstain_accuracy": nv,
            "threshold_accuracy": t,
            "always_abstain_beats_threshold": a > t,
        }));
    }
    json!({
        "abstention": {
            "n_questions": n,
            "n_grid": N_GRID,
            "threshold": THRESHOLD,
            "answerable_rate": ANSWERABLE_RATE,
            "rows": rows,
            "rank_flip_unlabeled_share": flip,
            "never_abstain_below_threshold_everywhere": never_below_threshold,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_grid_size() {
        let a = run_abstention_flip(7, 500);
        assert_eq!(a, run_abstention_flip(7, 500));
        assert_eq!(a["abstention"]["rows"].as_array().unwrap().len(), 20);
    }

    #[test]
    fn full_labels_favour_threshold_and_flip_exists() {
        let a = run_abstention_flip(7, 3000);
        let r = &a["abstention"]["rows"][0];
        assert!(r["threshold_accuracy"].as_f64() > r["always_abstain_accuracy"].as_f64());
        assert!(a["abstention"]["rank_flip_unlabeled_share"].as_f64().is_some());
    }

    #[test]
    fn always_abstain_accuracy_non_decreasing() {
        let a = run_abstention_flip(3, 400);
        let v: Vec<f64> = a["abstention"]["rows"].as_array().unwrap().iter()
            .map(|r| r["always_abstain_accuracy"].as_f64().unwrap()).collect();
        assert!(v.windows(2).all(|w| w[1] >= w[0]));
    }
}
