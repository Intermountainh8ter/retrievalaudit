//! Target-withhold sim: threshold set so unanswerable questions are accepted
//! at a stated rate; reports the answerable questions falsely withheld per d'.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Map, Value};

const TARGET_ACCEPT: f64 = 0.133;
const DPRIMES: [f64; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

pub fn run_target_withhold(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut by_d = Map::new();
    let mut shares = Vec::new();
    for d in DPRIMES {
        let mut un: Vec<f64> = (0..n).map(|_| normal(&mut rng)).collect();
        let an: Vec<f64> = (0..n).map(|_| d + normal(&mut rng)).collect();
        un.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // accept iff score >= threshold; accepted count = round(target * n)
        let n_acc = (TARGET_ACCEPT * n as f64).round() as usize;
        let threshold = un[n - n_acc.max(1)];
        let un_acc = un.iter().filter(|&&s| s >= threshold).count();
        let fw = an.iter().filter(|&&s| s < threshold).count();
        let share = fw as f64 / n as f64;
        shares.push(share);
        by_d.insert(
            format!("{d:.1}"),
            json!({
                "threshold": threshold,
                "unanswerable_accept_rate": un_acc as f64 / n as f64,
                "false_withholds": fw,
                "false_withhold_share": share,
            }),
        );
    }
    let monotone = shares.windows(2).all(|w| w[1] < w[0]);
    json!({
        "target_withhold": {
            "n_per_class": n,
            "target_accept_rate": TARGET_ACCEPT,
            "by_dprime": by_d,
        },
        "summary": {
            "false_withhold_share_at_target_dprime_1_0": shares[0],
            "false_withhold_share_at_target_dprime_2_0": shares[2],
            "false_withhold_share_at_target_dprime_3_0": shares[4],
            "monotone_decreasing": monotone,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_monotone() {
        let a = run_target_withhold(7, 4000);
        assert_eq!(a, run_target_withhold(7, 4000));
        assert_eq!(a["summary"]["monotone_decreasing"], true);
    }

    #[test]
    fn near_theory_at_d2() {
        let v = run_target_withhold(7, 20000);
        let s = v["summary"]["false_withhold_share_at_target_dprime_2_0"].as_f64().unwrap();
        assert!(s > 0.15 && s < 0.23, "{s}");
    }
}
