//! Deletion-leak sim: result-only versus traversal-path deletion audit on a
//! synthetic index with tombstoned items, over a deleted-fraction grid.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const N_ITEMS: usize = 10000;
const VISITS: usize = 8;
const TOP_K: usize = 5;
const GRID: [f64; 5] = [0.5, 0.6, 0.7, 0.8, 0.9];

pub fn run_deletion_leak_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut perm: Vec<usize> = (0..N_ITEMS).collect();
    perm.shuffle(&mut rng);
    let queries: Vec<Vec<usize>> = (0..n)
        .map(|_| (0..VISITS).map(|_| rng.gen_range(0..N_ITEMS)).collect())
        .collect();
    let mut rows = Vec::new();
    let mut gaps = Vec::new();
    for &f in GRID.iter() {
        let n_del = (f * N_ITEMS as f64).round() as usize;
        let mut deleted = vec![false; N_ITEMS];
        for &id in perm.iter().take(n_del) {
            deleted[id] = true;
        }
        let (mut result_flags, mut touch_flags) = (0usize, 0usize);
        for q in &queries {
            if q.iter().any(|&i| deleted[i]) {
                touch_flags += 1;
            }
            let returned: Vec<usize> = q.iter().copied().filter(|&i| !deleted[i]).take(TOP_K).collect();
            if returned.iter().any(|&i| deleted[i]) {
                result_flags += 1;
            }
        }
        let denom = n.max(1) as f64;
        let (rr, tr) = (result_flags as f64 / denom, touch_flags as f64 / denom);
        gaps.push(tr - rr);
        rows.push(json!({
            "deleted_fraction": f,
            "result_audit_flag_rate": rr,
            "path_audit_flag_rate": tr,
            "gap": tr - rr,
        }));
    }
    let monotone = gaps.windows(2).all(|w| w[1] >= w[0]);
    json!({
        "deletion_leak_sim": {
            "n_queries": n, "n_items": N_ITEMS, "visits_per_query": VISITS,
            "top_k": TOP_K, "seed": seed, "grid": rows,
        },
        "summary": {
            "touch_rate_minus_result_rate_at_f_0_70": gaps[2],
            "gap_monotone_nondecreasing": monotone,
        },
    })
}
