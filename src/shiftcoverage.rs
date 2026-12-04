//! Shift coverage: calibrate an accepted-wrong budget on one score distribution,
//! then measure the realised accepted-wrong rate when wrong-answer scores shift up.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const ALPHA: f64 = 0.1;
const P_CORRECT: f64 = 0.6;
const MU_CORRECT: f64 = 2.0;
const MU_WRONG: f64 = 0.0;
const DELTAS: [(f64, &str); 5] = [(0.0, "0_00"), (0.25, "0_25"), (0.5, "0_50"), (0.75, "0_75"), (1.0, "1_00")];

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// (score, is_wrong)
fn draw(rng: &mut Pcg64Mcg, n: usize, wrong_shift: f64) -> Vec<(f64, bool)> {
    (0..n)
        .map(|_| {
            if rng.gen::<f64>() < P_CORRECT {
                (MU_CORRECT + normal(rng), false)
            } else {
                (MU_WRONG + wrong_shift + normal(rng), true)
            }
        })
        .collect()
}

/// Lowest threshold whose calibration accepted set satisfies (wrong+1)/(accepted+1) <= alpha.
fn calibrate(mut cal: Vec<(f64, bool)>) -> f64 {
    cal.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let (mut wrong, mut best) = (0usize, f64::INFINITY);
    for (i, (s, w)) in cal.iter().enumerate() {
        if *w {
            wrong += 1;
        }
        if (wrong as f64 + 1.0) / (i as f64 + 2.0) <= ALPHA {
            best = *s;
        }
    }
    best
}

pub fn run_shift_coverage(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let threshold = calibrate(draw(&mut rng, n, 0.0));
    let mut by = serde_json::Map::new();
    let mut gaps = vec![];
    let mut flat = serde_json::Map::new();
    for (delta, key) in DELTAS {
        let test = draw(&mut rng, n, delta);
        let acc: Vec<_> = test.iter().filter(|(s, _)| *s >= threshold).collect();
        let wrong = acc.iter().filter(|(_, w)| *w).count();
        let rate = if acc.is_empty() { 0.0 } else { wrong as f64 / acc.len() as f64 };
        let gap = rate - ALPHA;
        gaps.push(gap);
        by.insert(
            key.to_string(),
            json!({"delta": delta, "n_accepted": acc.len(), "n_accepted_wrong": wrong, "accepted_wrong_rate": rate, "gap": gap}),
        );
        flat.insert(format!("gap_at_delta_{key}"), json!(gap));
    }
    let monotone = gaps.windows(2).all(|w| w[1] >= w[0]);
    let mut shift = serde_json::Map::new();
    shift.insert("n".into(), json!(n));
    shift.insert("alpha".into(), json!(ALPHA));
    shift.insert("p_correct".into(), json!(P_CORRECT));
    shift.insert("threshold".into(), json!(threshold));
    shift.insert("by_delta".into(), Value::Object(by));
    shift.insert("gap_non_decreasing".into(), json!(monotone));
    shift.extend(flat);
    json!({ "shift": Value::Object(shift) })
}
