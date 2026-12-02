//! Pinpoint corruption: how many wrong-sentence-index citations a verifier
//! with a tolerance window around the cited index rejects.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const DOC_SENTENCES: usize = 20;
const CITED_INDEX: usize = 10;
const MAX_OFFSET: i64 = 5;

fn sentence(doc: usize, idx: usize) -> String {
    format!("doc{doc} sentence{idx} states a distinct fact")
}

/// Window verifier: accepts iff the claim text appears in a sentence within
/// `window` of the pinpoint. `None` window means whole-document search.
fn accepts(doc: usize, pinpoint: usize, claim: &str, window: Option<usize>) -> bool {
    let (lo, hi) = match window {
        Some(w) => (pinpoint.saturating_sub(w), (pinpoint + w).min(DOC_SENTENCES - 1)),
        None => (0, DOC_SENTENCES - 1),
    };
    (lo..=hi).any(|i| sentence(doc, i) == claim)
}

pub fn run_pinpoint(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let windows: [(&str, Option<usize>); 4] = [
        ("window_0", Some(0)),
        ("window_1", Some(1)),
        ("window_2", Some(2)),
        ("document_level", None),
    ];
    let mut rejected = [0usize; 4];
    for doc in 0..n {
        let claim = sentence(doc, CITED_INDEX);
        let mag = rng.gen_range(1..=MAX_OFFSET);
        let off = if rng.gen_bool(0.5) { mag } else { -mag };
        let pinpoint = (CITED_INDEX as i64 + off) as usize;
        for (k, (_, w)) in windows.iter().enumerate() {
            if !accepts(doc, pinpoint, &claim, *w) {
                rejected[k] += 1;
            }
        }
    }
    let rates: Vec<f64> = rejected.iter().map(|&r| r as f64 / n as f64).collect();
    let monotone = rates.windows(2).all(|p| p[0] >= p[1]);
    let mut out = serde_json::Map::new();
    for (k, (name, _)) in windows.iter().enumerate() {
        out.insert(name.to_string(), json!({ "detection_rate": rates[k], "rejected": rejected[k] }));
    }
    out.insert("always_accept".into(), json!({ "detection_rate": 0.0 }));
    out.insert("n_citations".into(), json!(n));
    out.insert("monotone_nonincreasing".into(), json!(monotone));
    json!({ "pinpoint_corruption": Value::Object(out) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordering_and_document_level_zero() {
        let v = run_pinpoint(7, 2000);
        let p = &v["pinpoint_corruption"];
        assert_eq!(p["window_0"]["detection_rate"].as_f64().unwrap(), 1.0);
        assert_eq!(p["document_level"]["detection_rate"].as_f64().unwrap(), 0.0);
        assert!(p["monotone_nonincreasing"].as_bool().unwrap());
        let w1 = p["window_1"]["detection_rate"].as_f64().unwrap();
        assert!((0.76..=0.84).contains(&w1));
    }

    #[test]
    fn deterministic() {
        assert_eq!(run_pinpoint(7, 100), run_pinpoint(7, 100));
    }
}
