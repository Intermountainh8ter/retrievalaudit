//! Withhold-floor sim: false-withhold share of supported answers, unsupported
//! answers delivered, and a net-useful score for a citation verifier over its
//! false-reject rate, with an always-withhold responder as the floor.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const GRID: [f64; 8] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.8];
const UNSUPPORTED_SHARE: f64 = 0.2;
const MISS_RATE: f64 = 0.10;

pub fn run_withhold_floor_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let draws: Vec<(f64, f64)> = (0..n).map(|_| (rng.gen::<f64>(), rng.gen::<f64>())).collect();
    let denom = n.max(1) as f64;
    let n_supported = draws.iter().filter(|d| d.0 >= UNSUPPORTED_SHARE).count();
    let sup_denom = n_supported.max(1) as f64;
    let mut rows = Vec::new();
    let (mut fw_pt, mut ud_pt) = (0.0, 0.0);
    let mut min_ud = f64::MAX;
    let mut net_below_floor_ok = true;
    for &r in GRID.iter() {
        let (mut withheld_sup, mut deliv_sup, mut deliv_unsup) = (0usize, 0usize, 0usize);
        for &(a, b) in &draws {
            if a < UNSUPPORTED_SHARE {
                deliv_unsup += (b < MISS_RATE) as usize;
            } else if b < r {
                withheld_sup += 1;
            } else {
                deliv_sup += 1;
            }
        }
        let fw = withheld_sup as f64 / sup_denom;
        let ud = deliv_unsup as f64 / denom;
        let net = (deliv_sup as f64 - deliv_unsup as f64) / denom;
        min_ud = min_ud.min(ud);
        if r <= 0.5 && net <= 0.0 {
            net_below_floor_ok = false;
        }
        if (r - 0.3).abs() < 1e-12 {
            fw_pt = fw;
            ud_pt = ud;
        }
        rows.push(json!({
            "false_reject_rate": r, "false_withhold_share": fw,
            "unsupported_delivered_share": ud, "net_useful": net,
        }));
    }
    json!({
        "withhold_floor": {
            "n_answers": n, "seed": seed, "unsupported_share": UNSUPPORTED_SHARE,
            "verifier_miss_rate": MISS_RATE, "grid": rows,
            "always_withhold": {"unsupported_delivered_share": 0.0, "net_useful": 0.0, "false_withhold_share": 1.0},
            "false_withhold_share_at_reject_0_30": fw_pt,
            "unsupported_delivered_share_at_reject_0_30": ud_pt,
            "always_withhold_lowest_unsupported_delivered": 0.0 < min_ud,
            "always_withhold_net_below_verifiers_reject_le_0_50": net_below_floor_ok,
        },
    })
}
