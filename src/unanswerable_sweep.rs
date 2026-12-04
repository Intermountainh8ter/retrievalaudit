//! Unanswerable-share sweep: how a fixed binary withhold rule's headline
//! withhold figures move with the share of unanswerable questions.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Map, Value};

const SD: f64 = 0.15;
const THRESHOLD: f64 = 0.65;
const ANSWERABLE_MEAN: f64 = 0.8;
const UNANSWERABLE_MEAN: f64 = 0.2;
const SHARES: [f64; 10] = [0.05, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50];

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 {
        0.0
    } else {
        a as f64 / b as f64
    }
}

pub fn run_unanswerable_sweep(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut by_share = Map::new();
    let (mut fw_min, mut fw_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for share in SHARES {
        let n_un = (n as f64 * share).round() as usize;
        let n_an = n - n_un;
        let mut false_w = 0usize;
        for _ in 0..n_an {
            if ANSWERABLE_MEAN + SD * normal(&mut rng) < THRESHOLD {
                false_w += 1;
            }
        }
        let mut true_w = 0usize;
        for _ in 0..n_un {
            if UNANSWERABLE_MEAN + SD * normal(&mut rng) < THRESHOLD {
                true_w += 1;
            }
        }
        let fw_rate = ratio(false_w, n_an);
        fw_min = fw_min.min(fw_rate);
        fw_max = fw_max.max(fw_rate);
        by_share.insert(
            format!("{share:.2}"),
            json!({
                "n_answerable": n_an,
                "n_unanswerable": n_un,
                "false_withholds": false_w,
                "true_withholds": true_w,
                "answerable_false_withhold_rate": fw_rate,
                "unanswerable_withhold_rate": ratio(true_w, n_un),
                "false_withhold_rate_all_questions": ratio(false_w, n),
                "false_share_of_withholds": ratio(false_w, false_w + true_w),
            }),
        );
    }
    json!({
        "unanswerable_sweep": {
            "n_per_share": n,
            "score_sd": SD,
            "threshold": THRESHOLD,
            "by_share": by_share,
            "answerable_false_withhold_range": fw_max - fw_min,
        }
    })
}
