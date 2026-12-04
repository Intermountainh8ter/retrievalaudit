//! Risk-coverage sim: two score shapes tuned to equal selective risk at 90%
//! coverage, compared by AURC and by curve crossings.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const UNSUPPORTED_SHARE: f64 = 0.2;
const TIGHT_COVERAGE: f64 = 0.90;

fn std_normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Selective risk at each coverage in `covs`: unsupported share among the top ceil(c*n) scores.
fn risks(scores: &[(f64, bool)], covs: &[f64]) -> Vec<f64> {
    let mut s = scores.to_vec();
    s.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut prefix = vec![0usize; s.len() + 1];
    for (i, x) in s.iter().enumerate() {
        prefix[i + 1] = prefix[i] + usize::from(x.1);
    }
    covs.iter()
        .map(|&c| {
            let k = ((c * s.len() as f64).ceil() as usize).clamp(1, s.len());
            prefix[k] as f64 / k as f64
        })
        .collect()
}

pub fn run_risk_coverage_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let unsupported: Vec<bool> = (0..n).map(|_| rng.gen::<f64>() < UNSUPPORTED_SHARE).collect();
    let z: Vec<f64> = (0..n).map(|_| std_normal(&mut rng)).collect();
    let tail: Vec<bool> = (0..n).map(|_| rng.gen::<f64>() < 0.03).collect();
    let a: Vec<(f64, bool)> = (0..n)
        .map(|i| (if unsupported[i] { z[i] } else { z[i] + 2.0 }, unsupported[i]))
        .collect();
    let shape_b = |m: f64| -> Vec<(f64, bool)> {
        (0..n)
            .map(|i| {
                let s = if unsupported[i] {
                    z[i]
                } else if tail[i] {
                    2.5 * z[i]
                } else {
                    z[i] + m
                };
                (s, unsupported[i])
            })
            .collect()
    };
    let target = risks(&a, &[TIGHT_COVERAGE])[0];
    let (mut lo, mut hi) = (0.0f64, 10.0f64);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        // risk falls as m grows
        if risks(&shape_b(mid), &[TIGHT_COVERAGE])[0] > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let m = 0.5 * (lo + hi);
    let b = shape_b(m);
    let risk_b90 = risks(&b, &[TIGHT_COVERAGE])[0];

    let full: Vec<f64> = (1..=100).map(|i| i as f64 / 100.0).collect();
    let ra = risks(&a, &full);
    let rb = risks(&b, &full);
    let aurc_a = ra.iter().sum::<f64>() / ra.len() as f64;
    let aurc_b = rb.iter().sum::<f64>() / rb.len() as f64;

    let mut crossings = 0usize;
    let mut prev = 0.0f64;
    let mut grid = Vec::new();
    for i in 49..100 {
        let d = ra[i] - rb[i];
        grid.push(json!({"coverage": full[i], "risk_a": ra[i], "risk_b": rb[i]}));
        if d.abs() < 1e-9 {
            continue;
        }
        if prev != 0.0 && (d > 0.0) != (prev > 0.0) {
            crossings += 1;
        }
        prev = d;
    }
    let gap90 = (target - risk_b90).abs();
    json!({
        "risk_coverage_sim": {
            "n": n,
            "unsupported_share": UNSUPPORTED_SHARE,
            "tuned_main_component_mean_b": m,
            "risk_at_90_a": target,
            "risk_at_90_b": risk_b90,
            "risk_gap_at_90_abs": gap90,
            "aurc_a": aurc_a,
            "aurc_b": aurc_b,
            "aurc_gap_abs": (aurc_a - aurc_b).abs(),
            "crossings_50_100": crossings,
            "tuned_within_0_002": gap90 < 0.002,
            "grid_50_100": grid,
        }
    })
}
