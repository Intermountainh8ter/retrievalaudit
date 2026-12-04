//! Link-failure sim: share of correct answers lost to withhold-on-failure,
//! with and without one link re-check, over a per-attempt failure-rate grid.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const GRID: [f64; 3] = [0.05, 0.10, 0.20];

pub fn run_link_failure_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let draws: Vec<(f64, f64)> = (0..n).map(|_| (rng.gen::<f64>(), rng.gen::<f64>())).collect();
    let denom = n.max(1) as f64;
    let mut rows = Vec::new();
    let (mut no_re, mut one_re) = (0.0, 0.0);
    for &q in GRID.iter() {
        let lost0 = draws.iter().filter(|d| d.0 < q).count();
        let lost1 = draws.iter().filter(|d| d.0 < q && d.1 < q).count();
        let (a, b) = (lost0 as f64 / denom, lost1 as f64 / denom);
        if (q - 0.10).abs() < 1e-12 {
            no_re = a;
            one_re = b;
        }
        rows.push(json!({
            "failure_rate": q,
            "lost_correct_share_no_recheck": a,
            "lost_correct_share_one_recheck": b,
        }));
    }
    json!({
        "link_failure_sim": {
            "n_answers": n, "seed": seed, "grid": rows,
            "lost_correct_share_no_recheck_at_q_0_10": no_re,
            "lost_correct_share_one_recheck_at_q_0_10": one_re,
        },
    })
}
