//! Withhold rules: false-withhold and missed-unsupported rates of a binary
//! threshold rule versus a three-way rule that flags the middle band.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const SD: f64 = 0.15;
const BINARY_T: f64 = 0.65;
const WITHHOLD_BELOW: f64 = 0.35;
const FLAG_BELOW: f64 = 0.65;

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// (class name, share, mean)
const CLASSES: [(&str, f64, f64); 3] = [("supported", 0.5, 0.8), ("partial", 0.25, 0.55), ("unsupported", 0.25, 0.2)];

pub fn run_withhold_rules(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut counts = serde_json::Map::new();
    // per class: [n, binary_withheld, three_withheld, three_flagged]
    let mut tally = [[0usize; 4]; 3];
    for (i, (_, share, mean)) in CLASSES.iter().enumerate() {
        let m = (n as f64 * share).round() as usize;
        tally[i][0] = m;
        for _ in 0..m {
            let s = mean + SD * normal(&mut rng);
            if s < BINARY_T {
                tally[i][1] += 1;
            }
            if s < WITHHOLD_BELOW {
                tally[i][2] += 1;
            } else if s < FLAG_BELOW {
                tally[i][3] += 1;
            }
        }
        counts.insert(
            CLASSES[i].0.to_string(),
            json!({"n": m, "binary_withheld": tally[i][1], "three_way_withheld": tally[i][2], "three_way_flagged": tally[i][3]}),
        );
    }
    let r = |a: usize, b: usize| a as f64 / b as f64;
    let (s, u) = (&tally[0], &tally[2]);
    let b_fw = r(s[1], s[0]);
    let t_fw = r(s[2], s[0]);
    let b_miss = 1.0 - r(u[1], u[0]);
    let t_miss = 1.0 - r(u[2], u[0]);
    json!({
        "withhold_rules": {
            "n": n,
            "score_sd": SD,
            "binary_threshold": BINARY_T,
            "three_way_withhold_below": WITHHOLD_BELOW,
            "three_way_flag_below": FLAG_BELOW,
            "classes": counts,
            "binary": {"false_withhold_rate": b_fw, "missed_unsupported_rate": b_miss},
            "three_way": {
                "false_withhold_rate": t_fw,
                "missed_unsupported_rate": t_miss,
                "supported_flag_rate": r(s[3], s[0]),
            },
            "missed_unsupported_gap": t_miss - b_miss,
        }
    })
}
