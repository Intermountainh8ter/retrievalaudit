//! FDR sim: Benjamini-Hochberg per-sentence withholding vs one answer-level
//! min-score threshold, at the same false-discovery budget.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const Q: f64 = 0.10;
const SENT: usize = 4;
const P_UNSUP: f64 = 0.3;
const SD: f64 = 0.15;
const MU_SUP: f64 = 0.7;
const MU_UNSUP: f64 = 0.5;

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// answers of (score, unsupported) sentences
fn draw(rng: &mut Pcg64Mcg, n: usize) -> Vec<[(f64, bool); SENT]> {
    (0..n)
        .map(|_| {
            let mut a = [(0.0, false); SENT];
            for s in a.iter_mut() {
                let unsup = rng.gen::<f64>() < P_UNSUP;
                let mu = if unsup { MU_UNSUP } else { MU_SUP };
                *s = (mu + SD * normal(rng), unsup);
            }
            a
        })
        .collect()
}

/// Lowest threshold on answer min-score with (unsup+1)/(kept+1) <= Q on sentences.
fn calibrate_answer(cal: &[[(f64, bool); SENT]]) -> f64 {
    let mut v: Vec<(f64, usize)> = cal
        .iter()
        .map(|a| {
            let m = a.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
            (m, a.iter().filter(|s| s.1).count())
        })
        .collect();
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let (mut wrong, mut kept, mut best) = (0usize, 0usize, f64::INFINITY);
    for (m, w) in v {
        wrong += w;
        kept += SENT;
        if (wrong as f64 + 1.0) / (kept as f64 + 1.0) <= Q {
            best = m;
        }
    }
    best
}

pub fn run_fdr_sim(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let cal = draw(&mut rng, n);
    let test = draw(&mut rng, n);

    let mut null: Vec<f64> = cal.iter().flatten().filter(|s| s.1).map(|s| s.0).collect();
    null.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n_null = null.len();

    // empirical p-value: (1 + #null >= s) / (n_null + 1)
    let pval = |s: f64| -> f64 {
        let below = null.partition_point(|x| *x < s);
        (1.0 + (n_null - below) as f64) / (n_null as f64 + 1.0)
    };
    let flat: Vec<(f64, bool)> = test.iter().flatten().copied().collect();
    let m = flat.len();
    let mut idx: Vec<usize> = (0..m).collect();
    let ps: Vec<f64> = flat.iter().map(|s| pval(s.0)).collect();
    idx.sort_by(|a, b| ps[*a].partial_cmp(&ps[*b]).unwrap());
    let mut k = 0usize;
    for (r, i) in idx.iter().enumerate() {
        if ps[*i] <= (r as f64 + 1.0) * Q / m as f64 {
            k = r + 1;
        }
    }
    let n_sup = flat.iter().filter(|s| !s.1).count();
    let (mut bh_kept, mut bh_false) = (0usize, 0usize);
    for i in idx.iter().take(k) {
        bh_kept += 1;
        if flat[*i].1 {
            bh_false += 1;
        }
    }
    let bh_fdp = if bh_kept == 0 { 0.0 } else { bh_false as f64 / bh_kept as f64 };
    let bh_share = (bh_kept - bh_false) as f64 / n_sup as f64;

    let thr = calibrate_answer(&cal);
    let (mut a_kept, mut a_false) = (0usize, 0usize);
    for a in &test {
        let mn = a.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
        if mn >= thr {
            a_kept += SENT;
            a_false += a.iter().filter(|s| s.1).count();
        }
    }
    let a_fdp = if a_kept == 0 { 0.0 } else { a_false as f64 / a_kept as f64 };
    let a_share = (a_kept - a_false) as f64 / n_sup as f64;

    json!({ "fdr_sim": {
        "n_answers": n, "sentences_per_answer": SENT, "q": Q,
        "unsupported_probability": P_UNSUP,
        "bh_kept_false_discovery_proportion": bh_fdp,
        "bh_kept_share_of_supported": bh_share,
        "bh_kept_sentences": bh_kept,
        "answer_level_threshold": thr,
        "answer_level_kept_false_discovery_proportion": a_fdp,
        "answer_level_kept_share_of_supported": a_share,
        "answer_level_kept_sentences": a_kept,
        "bh_share_minus_answer_level_share": bh_share - a_share,
    }})
}
