//! PPV sim: false-withhold share of a single-check versus a two-check
//! (both must flag) rule, over a grid of base rates of unsupported citations.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const TPR: f64 = 0.90;
const FPR: f64 = 0.10;
const LOW: f64 = 0.02;
const GRID: [f64; 7] = [0.01, 0.02, 0.05, 0.1, 0.2, 0.3, 0.5];

/// (withheld, supported among withheld) for the single and two-check rules.
fn simulate(rng: &mut Pcg64Mcg, n: usize, base: f64) -> [(usize, usize); 2] {
    let mut out = [(0usize, 0usize); 2];
    for _ in 0..n {
        let unsup = rng.gen::<f64>() < base;
        let p = if unsup { TPR } else { FPR };
        let a = rng.gen::<f64>() < p;
        let b = rng.gen::<f64>() < p;
        for (i, flag) in [a, a && b].into_iter().enumerate() {
            if flag {
                out[i].0 += 1;
                if !unsup {
                    out[i].1 += 1;
                }
            }
        }
    }
    out
}

fn share(c: (usize, usize)) -> f64 {
    if c.0 == 0 {
        0.0
    } else {
        c.1 as f64 / c.0 as f64
    }
}

pub fn run_ppv_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut grid = Vec::new();
    let (mut s_low, mut t_low) = (0.0, 0.0);
    for &base in GRID.iter() {
        let r = simulate(&mut rng, n, base);
        let (s, t) = (share(r[0]), share(r[1]));
        if base == LOW {
            s_low = s;
            t_low = t;
        }
        grid.push(json!({
            "base_rate": base,
            "single_check_false_withhold_share": s,
            "two_check_false_withhold_share": t,
            "single_check_withheld": r[0].0,
            "two_check_withheld": r[1].0,
        }));
    }
    json!({
        "single_check": {"false_withhold_share_at_low_base_rate": s_low},
        "two_check": {"false_withhold_share_at_low_base_rate": t_low},
        "ppv_sim": {
            "n_answers_per_base_rate": n,
            "tpr": TPR,
            "fpr": FPR,
            "low_base_rate": LOW,
            "grid": grid,
        },
    })
}
