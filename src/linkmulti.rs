//! Link-multi sim: share of correct answers withheld by a strict (any link
//! fails) and a lenient (two or more links fail) gate, over failure rate and
//! citations per answer.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const GRID: [f64; 5] = [0.05, 0.08, 0.10, 0.14, 0.18];
const MAX_N: usize = 10;

pub fn run_link_multi_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let draws: Vec<[f64; MAX_N]> = (0..n)
        .map(|_| {
            let mut d = [0.0; MAX_N];
            for x in d.iter_mut() {
                *x = rng.gen::<f64>();
            }
            d
        })
        .collect();
    let denom = n.max(1) as f64;
    let mut rows = Vec::new();
    let (mut strict_pt, mut lenient_pt) = (0.0, 0.0);
    let mut monotone = true;
    let mut prev_q: Vec<f64> = vec![0.0; MAX_N];
    for &q in GRID.iter() {
        let mut prev_n = 0.0;
        for links in 1..=MAX_N {
            let (mut s, mut l) = (0usize, 0usize);
            for d in &draws {
                let f = d[..links].iter().filter(|&&x| x < q).count();
                s += (f >= 1) as usize;
                l += (f >= 2) as usize;
            }
            let (s, l) = (s as f64 / denom, l as f64 / denom);
            if s < prev_n || s < prev_q[links - 1] {
                monotone = false;
            }
            prev_n = s;
            prev_q[links - 1] = s;
            if (q - 0.10).abs() < 1e-12 && links == 5 {
                strict_pt = s;
                lenient_pt = l;
            }
            rows.push(json!({
                "failure_rate": q, "links": links,
                "strict_withhold_share": s, "lenient_withhold_share": l,
            }));
        }
    }
    json!({
        "link_multi_sim": {
            "n_answers": n, "seed": seed, "grid": rows,
            "strict_withhold_share_at_q_0_10_n_5": strict_pt,
            "lenient_withhold_share_at_q_0_10_n_5": lenient_pt,
            "strict_monotone_nondecreasing": monotone,
        },
    })
}
