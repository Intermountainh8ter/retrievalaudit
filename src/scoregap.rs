//! Score-gap sim: max-score vs rank1-minus-rank2 gap withholding at the same
//! accepted-wrong budget, across correlation of the top-2 retrieval scores.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const BUDGET: f64 = 0.05;
const SD: f64 = 0.1;
const MU_TRUE: f64 = 0.7;
const MU_DIST: f64 = 0.5;
const RHOS: [(f64, &str); 5] = [(0.0, "0_00"), (0.25, "0_25"), (0.5, "0_50"), (0.75, "0_75"), (0.9, "0_90")];

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// (max score, gap, answerable)
fn draw(rng: &mut Pcg64Mcg, n: usize, rho: f64) -> Vec<(f64, f64, bool)> {
    (0..n)
        .map(|_| {
            let answerable = rng.gen::<f64>() < 0.5;
            let z = normal(rng);
            let n1 = SD * (rho.sqrt() * z + (1.0 - rho).sqrt() * normal(rng));
            let n2 = SD * (rho.sqrt() * z + (1.0 - rho).sqrt() * normal(rng));
            let a = (if answerable { MU_TRUE } else { MU_DIST }) + n1;
            let b = MU_DIST + n2;
            let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
            (hi, hi - lo, answerable)
        })
        .collect()
}

/// Lowest threshold whose accepted set satisfies (wrong+1)/(accepted+1) <= budget.
fn calibrate(mut cal: Vec<(f64, bool)>) -> f64 {
    cal.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let (mut wrong, mut best) = (0usize, f64::INFINITY);
    for (i, (s, answerable)) in cal.iter().enumerate() {
        if !*answerable {
            wrong += 1;
        }
        if (wrong as f64 + 1.0) / (i as f64 + 2.0) <= BUDGET {
            best = *s;
        }
    }
    best
}

/// (coverage of answerable, accepted-wrong rate)
fn evaluate(test: &[(f64, bool)], thr: f64) -> (f64, f64) {
    let acc: Vec<_> = test.iter().filter(|(s, _)| *s >= thr).collect();
    let wrong = acc.iter().filter(|(_, a)| !*a).count();
    let right = acc.len() - wrong;
    let n_ans = test.iter().filter(|(_, a)| *a).count();
    let cov = if n_ans == 0 { 0.0 } else { right as f64 / n_ans as f64 };
    let rate = if acc.is_empty() { 0.0 } else { wrong as f64 / acc.len() as f64 };
    (cov, rate)
}

pub fn run_score_gap(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut by = serde_json::Map::new();
    let mut flat = serde_json::Map::new();
    let mut diffs = vec![];
    let mut max_rate_dev: f64 = 0.0;
    for (rho, key) in RHOS {
        let cal = draw(&mut rng, n, rho);
        let test = draw(&mut rng, n, rho);
        let pick = |v: &[(f64, f64, bool)], gap: bool| -> Vec<(f64, bool)> {
            v.iter().map(|(m, g, a)| (if gap { *g } else { *m }, *a)).collect()
        };
        let t_max = calibrate(pick(&cal, false));
        let t_gap = calibrate(pick(&cal, true));
        let (cov_max, rate_max) = evaluate(&pick(&test, false), t_max);
        let (cov_gap, rate_gap) = evaluate(&pick(&test, true), t_gap);
        let diff = cov_gap - cov_max;
        diffs.push(diff);
        max_rate_dev = max_rate_dev.max((rate_max - BUDGET).abs()).max((rate_gap - BUDGET).abs());
        by.insert(
            key.to_string(),
            json!({"rho": rho, "threshold_max": t_max, "threshold_gap": t_gap,
                   "coverage_max": cov_max, "coverage_gap": cov_gap,
                   "accepted_wrong_rate_max": rate_max, "accepted_wrong_rate_gap": rate_gap,
                   "gap_minus_max": diff}),
        );
        flat.insert(format!("gap_minus_max_at_rho_{key}"), json!(diff));
    }
    let non_decreasing = diffs.windows(2).all(|w| w[1] >= w[0] - 0.01);
    let mut out = serde_json::Map::new();
    out.insert("n".into(), json!(n));
    out.insert("budget".into(), json!(BUDGET));
    out.insert("by_rho".into(), Value::Object(by));
    out.insert("advantage_non_decreasing_within_0_01".into(), json!(non_decreasing));
    out.insert("max_abs_accepted_wrong_rate_deviation".into(), json!(max_rate_dev));
    out.extend(flat);
    json!({ "coverage_at_budget": Value::Object(out) })
}
