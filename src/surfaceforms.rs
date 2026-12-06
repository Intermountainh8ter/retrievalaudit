//! Surface forms: false-withhold rate of a raw whitespace-split 0.8 token-overlap
//! verifier, versus the same verifier after normalisation, when supported cited
//! spans differ from the claim only by a raw-string surface change.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

const CLAIM_TOKENS: usize = 8;
const MIN_MATCH: usize = 7; // ceil(0.8 * 8)
const P_CHANGE: f64 = 0.25;
const NBSP: char = '\u{00A0}';

pub const CLASSES: [&str; 5] = ["case", "punctuation", "nbsp", "hyphenation", "thousands"];

const WORDS: [&str; 24] = [
    "retrieval", "passage", "citation", "support", "verifier", "evidence", "document", "answer",
    "corpus", "ranking", "context", "grounded", "faithful", "pipeline", "reranker", "chunking",
    "indexing", "embedding", "benchmark", "baseline", "coverage", "threshold", "sentence", "claim",
];

fn base_token(class: &str, rng: &mut Pcg64Mcg) -> String {
    if class == "thousands" {
        rng.gen_range(1000u32..10_000_000).to_string()
    } else {
        WORDS[rng.gen_range(0..WORDS.len())].to_string()
    }
}

fn change(class: &str, tok: &str, rng: &mut Pcg64Mcg) -> String {
    match class {
        "case" => tok.to_uppercase(),
        "punctuation" => format!("{tok}{}", [',', '.', ';', ')'][rng.gen_range(0..4)]),
        "nbsp" => format!("{tok}{NBSP}"),
        "hyphenation" => {
            let at = rng.gen_range(2..tok.len() - 1);
            format!("{}-{}", &tok[..at], &tok[at..])
        }
        _ => {
            let mut out = String::new();
            for (i, c) in tok.chars().enumerate() {
                if i > 0 && (tok.len() - i) % 3 == 0 {
                    out.push(',');
                }
                out.push(c);
            }
            out
        }
    }
}

/// Normalisation: lowercase, drop NBSP, edge punctuation, hyphens and thousands commas.
fn normalise(tok: &str) -> String {
    tok.to_lowercase()
        .chars()
        .filter(|c| *c != NBSP && *c != '-' && *c != ',' && *c != '.' && *c != ';' && *c != ')')
        .collect()
}

/// Returns (raw_withheld, normalised_withheld) out of `n`.
fn class_counts(class: &str, rng: &mut Pcg64Mcg, n: usize) -> (usize, usize) {
    let (mut raw_w, mut norm_w) = (0, 0);
    for _ in 0..n {
        let claim: Vec<String> = (0..CLAIM_TOKENS).map(|_| base_token(class, rng)).collect();
        let span: Vec<String> = claim
            .iter()
            .map(|t| if rng.gen_bool(P_CHANGE) { change(class, t, rng) } else { t.clone() })
            .collect();
        // the span is rendered with ASCII spaces and re-split on ASCII space only
        let rendered = span.join(" ");
        let toks: Vec<&str> = rendered.split(' ').collect();
        let raw = toks.iter().zip(&claim).filter(|(a, b)| a == b).count();
        let norm = toks.iter().zip(&claim).filter(|(a, b)| normalise(a) == **b).count();
        raw_w += (raw < MIN_MATCH) as usize;
        norm_w += (norm < MIN_MATCH) as usize;
    }
    (raw_w, norm_w)
}

/// Exact P(Binomial(8,p) >= 2).
fn analytic(p: f64) -> f64 {
    let q = 1.0 - p;
    1.0 - q.powi(8) - 8.0 * p * q.powi(7)
}

pub fn run_surface_forms(seed: u64, n: usize) -> Value {
    let mut per_class = serde_json::Map::new();
    for (i, class) in CLASSES.iter().enumerate() {
        let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(i as u64 * 1_000_003));
        let (r, m) = class_counts(class, &mut rng, n);
        per_class.insert(
            class.to_string(),
            json!({
                "n": n,
                "raw": {"n_withheld": r, "false_withhold_rate": r as f64 / n as f64},
                "normalised": {"n_withheld": m, "false_withhold_rate": m as f64 / n as f64},
                "analytic_raw": analytic(P_CHANGE),
            }),
        );
    }
    json!({"claim_tokens": CLAIM_TOKENS, "min_match_tokens": MIN_MATCH, "p_change": P_CHANGE, "per_class": per_class})
}
