//! Audit-size sim: how often a keep-threshold set from n audited supported
//! citations realises held-out recall below the 0.90 target, per n.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const TARGET: f64 = 0.90;
const MU: f64 = 0.7;
const SD: f64 = 0.15;
const SIZES: [usize; 6] = [20, 50, 100, 200, 500, 1000];

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen();
    MU + SD * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn ln_choose_table(n: usize) -> Vec<f64> {
    let mut lf = vec![0.0; n + 1];
    for i in 1..=n {
        lf[i] = lf[i - 1] + (i as f64).ln();
    }
    lf
}

/// P(X >= x) for X ~ Binomial(n, p).
fn upper_tail(lf: &[f64], n: usize, x: usize, p: f64) -> f64 {
    if x == 0 {
        return 1.0;
    }
    let (lp, lq) = (p.ln(), (1.0 - p).ln());
    (x..=n)
        .map(|k| (lf[n] - lf[k] - lf[n - k] + k as f64 * lp + (n - k) as f64 * lq).exp())
        .sum()
}

/// Two-sided 95% Clopper-Pearson interval for x successes of n.
pub fn clopper_pearson(lf: &[f64], n: usize, x: usize) -> (f64, f64) {
    let bisect = |f: &dyn Fn(f64) -> f64| {
        let (mut lo, mut hi) = (1e-12, 1.0 - 1e-12);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if f(mid) < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    // upper_tail(x, p) increases in p; lower bound solves it = 0.025.
    let lower = if x == 0 { 0.0 } else { bisect(&|p| upper_tail(lf, n, x, p) - 0.025) };
    // P(X <= x | p) = 1 - upper_tail(x+1, p) decreases in p; upper bound solves it = 0.025.
    let upper = if x == n { 1.0 } else { bisect(&|p| 0.025 - (1.0 - upper_tail(lf, n, x + 1, p))) };
    (lower, upper)
}

pub fn run_audit_size_sim(seed: u64, reps: usize, heldout: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut held: Vec<f64> = (0..heldout).map(|_| normal(&mut rng)).collect();
    held.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let lf = ln_choose_table(*SIZES.last().unwrap());
    let mut rows = Vec::new();
    let (mut s50, mut s500) = (0.0, 0.0);
    let mut first_below_020: Option<usize> = None;
    for &n in SIZES.iter() {
        let k = (0.10 * n as f64).ceil() as usize;
        let mut short = 0usize;
        let mut recall_sum = 0.0;
        for _ in 0..reps {
            let mut a: Vec<f64> = (0..n).map(|_| normal(&mut rng)).collect();
            a.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let t = a[k - 1];
            let below = held.partition_point(|&v| v < t);
            let recall = (heldout - below) as f64 / heldout as f64;
            recall_sum += recall;
            if recall < TARGET {
                short += 1;
            }
        }
        let rate = short as f64 / reps as f64;
        let kept = n - k + 1;
        let (lo, hi) = clopper_pearson(&lf, n, kept);
        if n == 50 {
            s50 = rate;
        }
        if n == 500 {
            s500 = rate;
        }
        if rate < 0.20 && first_below_020.is_none() {
            first_below_020 = Some(n);
        }
        rows.push(json!({
            "n": n,
            "shortfall_rate": rate,
            "mean_realised_recall": recall_sum / reps as f64,
            "audit_recall": kept as f64 / n as f64,
            "clopper_pearson_lower": lo,
            "clopper_pearson_upper": hi,
            "clopper_pearson_width": hi - lo,
        }));
    }
    json!({
        "summary": {
            "realised_recall_shortfall_rate_at_n50": s50,
            "realised_recall_shortfall_rate_at_n500": s500,
            "first_n_with_shortfall_below_0_20": first_below_020,
            "shortfall_not_larger_at_n500_than_n50": s500 <= s50,
        },
        "audit_size_sim": {
            "target_recall": TARGET,
            "score_mean": MU,
            "score_sd": SD,
            "reps": reps,
            "heldout": heldout,
            "grid": rows,
        },
    })
}
