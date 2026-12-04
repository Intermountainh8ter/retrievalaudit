//! Two-verifier sim: withhold-if-either versus withhold-if-both on synthetic
//! Normal scores with correlated noise, over a noise-correlation grid.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const UNSUPPORTED_SHARE: f64 = 0.2;
const GRID: [f64; 3] = [0.0, 0.4, 0.8];
const HEADLINE: f64 = 0.8;

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1 = 1.0 - rng.gen::<f64>();
    let u2 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

struct Arm {
    kept: usize,
    kept_unsup: usize,
    sup_withheld: usize,
}

fn rate(a: &Arm) -> f64 {
    if a.kept == 0 { 0.0 } else { a.kept_unsup as f64 / a.kept as f64 }
}

fn simulate(rng: &mut Pcg64Mcg, n: usize, rho: f64) -> (Arm, Arm, usize) {
    let mut either = Arm { kept: 0, kept_unsup: 0, sup_withheld: 0 };
    let mut both = Arm { kept: 0, kept_unsup: 0, sup_withheld: 0 };
    let mut n_sup = 0usize;
    let (a, b) = (rho.sqrt(), (1.0 - rho).sqrt());
    for _ in 0..n {
        let unsup = rng.gen::<f64>() < UNSUPPORTED_SHARE;
        let mean = if unsup { -1.0 } else { 1.0 };
        let c = normal(rng);
        let s1 = mean + a * c + b * normal(rng);
        let s2 = mean + a * c + b * normal(rng);
        let (f1, f2) = (s1 < 0.0, s2 < 0.0);
        if !unsup {
            n_sup += 1;
        }
        for (arm, withhold) in [(&mut either, f1 || f2), (&mut both, f1 && f2)] {
            if withhold {
                if !unsup {
                    arm.sup_withheld += 1;
                }
            } else {
                arm.kept += 1;
                if unsup {
                    arm.kept_unsup += 1;
                }
            }
        }
    }
    (either, both, n_sup)
}

pub fn run_two_verifier_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut grid = Vec::new();
    let (mut gap_head, mut gap_zero) = (0.0, 0.0);
    let mut either_always_more = true;
    for &rho in GRID.iter() {
        let (e, b, n_sup) = simulate(&mut rng, n, rho);
        let gap = rate(&e) - rate(&b);
        let (we, wb) = (
            e.sup_withheld as f64 / n_sup as f64,
            b.sup_withheld as f64 / n_sup as f64,
        );
        if rho == HEADLINE {
            gap_head = gap;
        }
        if rho == 0.0 {
            gap_zero = gap;
        }
        either_always_more &= we > wb;
        grid.push(json!({
            "noise_correlation": rho,
            "either_kept_unsupported_rate": rate(&e),
            "both_kept_unsupported_rate": rate(&b),
            "kept_unsupported_rate_gap": gap,
            "either_withheld_supported_share": we,
            "both_withheld_supported_share": wb,
            "either_kept": e.kept,
            "both_kept": b.kept,
        }));
    }
    json!({
        "union_minus_intersection": {
            "kept_unsupported_rate_gap": gap_head,
            "abs_gap_at_corr_0_0_larger_than_at_0_8": gap_zero.abs() > gap_head.abs(),
            "either_withholds_more_supported_at_every_corr": either_always_more,
        },
        "two_verifier_sim": {
            "n_claims_per_correlation": n,
            "unsupported_share": UNSUPPORTED_SHARE,
            "headline_correlation": HEADLINE,
            "grid": grid,
        },
    })
}
