//! Model-free withhold-cause simulation: every withheld answer is labelled as
//! retrieval miss, verifier false reject of a retrieved supported claim, or
//! true unsupported, and the verifier false-reject rate is swept.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const ANSWERABLE_RATE: f64 = 0.8;
const RETRIEVAL_HIT_RATE: f64 = 0.75;
const REJECT_UNANSWERABLE: f64 = 0.9;
const HEADLINE_FALSE_REJECT: f64 = 0.1;
const SWEEP: [f64; 5] = [0.0, 0.05, 0.1, 0.2, 0.4];

struct Q {
    answerable: bool,
    hit: bool,
    u_reject: f64,
}

fn build(seed: u64, n: usize) -> Vec<Q> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed ^ 0x5717_7C4E);
    (0..n)
        .map(|_| Q {
            answerable: rng.gen::<f64>() < ANSWERABLE_RATE,
            hit: rng.gen::<f64>() < RETRIEVAL_HIT_RATE,
            u_reject: rng.gen::<f64>(),
        })
        .collect()
}

fn frac(a: usize, b: usize) -> Option<f64> {
    (b > 0).then(|| a as f64 / b as f64)
}

fn at(qs: &[Q], false_reject: f64) -> Value {
    let (mut miss, mut fr, mut tu) = (0usize, 0usize, 0usize);
    for q in qs {
        if q.answerable && !q.hit {
            miss += 1; // nothing supported was retrieved: always withheld
        } else if q.answerable {
            fr += (q.u_reject < false_reject) as usize;
        } else {
            tu += (q.u_reject < REJECT_UNANSWERABLE) as usize;
        }
    }
    let false_w = miss + fr;
    let total = false_w + tu;
    json!({
        "false_reject_rate": false_reject,
        "n_withheld": total,
        "n_retrieval_miss": miss,
        "n_verifier_false_reject": fr,
        "n_true_unsupported": tu,
        "n_false_withhold": false_w,
        "share_of_withholds": frac(false_w, total),
        "retrieval_miss_share_of_false_withholds": frac(miss, false_w),
        "verifier_false_reject_share_of_false_withholds": frac(fr, false_w),
        "dominant_false_withhold_cause": if miss > fr { "retrieval_miss" } else { "verifier_false_reject" },
    })
}

pub fn run_withhold_cause(seed: u64, n: usize) -> Value {
    let qs = build(seed, n);
    let sweep: Vec<Value> = SWEEP.iter().map(|&f| at(&qs, f)).collect();
    let head = at(&qs, HEADLINE_FALSE_REJECT);
    json!({
        "false_withhold": {
            "share_of_withholds": head["share_of_withholds"],
            "retrieval_miss_share_of_false_withholds": head["retrieval_miss_share_of_false_withholds"],
            "headline_false_reject_rate": HEADLINE_FALSE_REJECT,
            "headline": head,
            "sweep": sweep,
            "answerable_rate": ANSWERABLE_RATE,
            "retrieval_hit_rate": RETRIEVAL_HIT_RATE,
            "reject_unanswerable_rate": REJECT_UNANSWERABLE,
            "n_questions": n,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run_withhold_cause(7, 600), run_withhold_cause(7, 600));
    }

    #[test]
    fn causes_partition_withholds() {
        let v = run_withhold_cause(7, 3000);
        for s in v["false_withhold"]["sweep"].as_array().unwrap() {
            let g = |k: &str| s[k].as_u64().unwrap();
            assert_eq!(
                g("n_retrieval_miss") + g("n_verifier_false_reject") + g("n_true_unsupported"),
                g("n_withheld")
            );
            assert_eq!(g("n_retrieval_miss") + g("n_verifier_false_reject"), g("n_false_withhold"));
        }
    }

    #[test]
    fn false_reject_only_adds_withholds() {
        let v = run_withhold_cause(7, 3000);
        let w: Vec<u64> = v["false_withhold"]["sweep"].as_array().unwrap().iter().map(|s| s["n_withheld"].as_u64().unwrap()).collect();
        assert!(w.windows(2).all(|p| p[0] <= p[1]));
    }

    #[test]
    fn zero_false_reject_is_all_miss() {
        let s = at(&build(7, 1000), 0.0);
        assert_eq!(s["n_verifier_false_reject"], 0);
    }
}
