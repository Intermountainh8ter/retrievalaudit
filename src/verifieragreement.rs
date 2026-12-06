//! Verifier agreement: Jaccard agreement of the flag sets of a 0.8 and a 0.5
//! token-overlap citation verifier on identical synthetic 8-token citations,
//! per planted unsupported rate, with bootstrap intervals.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Map, Value};

const GRID: [(&str, f64); 3] = [("0.1", 0.1), ("0.25", 0.25), ("0.5", 0.5)];
const SPAN: usize = 8;
const NOISE: f64 = 0.1;
const BOOT: usize = 200;

/// (flagged by overlap<0.8, flagged by overlap<0.5)
fn flags(overlap_tokens: usize) -> (bool, bool) {
    let o = overlap_tokens as f64 / SPAN as f64;
    (o < 0.8, o < 0.5)
}

fn jaccard(items: &[(bool, bool)]) -> f64 {
    let inter = items.iter().filter(|f| f.0 && f.1).count();
    let union = items.iter().filter(|f| f.0 || f.1).count();
    if union == 0 {
        1.0
    } else {
        inter as f64 / union as f64
    }
}

pub fn run_verifier_agreement(seed: u64, n: usize) -> Value {
    let mut out = Map::new();
    for (ci, (key, rate)) in GRID.iter().enumerate() {
        let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(ci as u64));
        let items: Vec<(bool, bool)> = (0..n)
            .map(|_| {
                let replaced = if rng.gen::<f64>() < *rate {
                    rng.gen_range(0..=SPAN)
                } else {
                    (0..SPAN).filter(|_| rng.gen::<f64>() < NOISE).count()
                };
                flags(SPAN - replaced)
            })
            .collect();
        let point = jaccard(&items);
        let mut boots: Vec<f64> = (0..BOOT)
            .map(|_| {
                let s: Vec<(bool, bool)> =
                    (0..n).map(|_| items[rng.gen_range(0..n)]).collect();
                jaccard(&s)
            })
            .collect();
        boots.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let lo = boots[(BOOT as f64 * 0.025) as usize];
        let hi = boots[(BOOT as f64 * 0.975) as usize - 1];
        out.insert(
            key.to_string(),
            json!({
                "planted_rate": rate,
                "agreement": point,
                "ci95": [lo, hi],
                "flag_rate_overlap_lt_0_8": items.iter().filter(|f| f.0).count() as f64 / n as f64,
                "flag_rate_overlap_lt_0_5": items.iter().filter(|f| f.1).count() as f64 / n as f64,
            }),
        );
    }
    json!({
        "n_citations": n, "seed": seed, "span_tokens": SPAN,
        "supported_token_noise": NOISE, "bootstrap_resamples": BOOT,
        "negative_agreement": Value::Object(out),
    })
}
