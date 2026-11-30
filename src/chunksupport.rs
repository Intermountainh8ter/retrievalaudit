//! Chunk-support: share of supported 8-token spans that sit whole inside one
//! chunk of a pinned chunking configuration (single-chunk citation check).

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde_json::{json, Value};

pub const DOC_TOKENS: usize = 2048;
pub const SPAN_TOKENS: usize = 8;
pub const CHUNK_SIZES: [usize; 4] = [32, 64, 128, 256];
pub const OVERLAP_PCT: [usize; 3] = [0, 25, 50];

/// True when some chunk (start at multiples of `stride`, length `size`,
/// truncated at the document end) contains `[off, off+SPAN_TOKENS)`.
pub fn span_supported(off: usize, size: usize, stride: usize) -> bool {
    let end = off + SPAN_TOKENS;
    // latest chunk start not after the span start
    let s = (off / stride) * stride;
    // earlier starts only end earlier, so the latest start is the best candidate
    s + size.min(DOC_TOKENS - s) >= end
}

pub fn run_chunk_support(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    // offsets shared across configurations so rows differ only by chunking
    let offs: Vec<usize> = (0..n).map(|_| rng.gen_range(0..=DOC_TOKENS - SPAN_TOKENS)).collect();
    let mut out = serde_json::Map::new();
    let mut monotone = true;
    for ov in OVERLAP_PCT {
        let mut prev = 0.0;
        for size in CHUNK_SIZES {
            let stride = size - size * ov / 100;
            let ok = offs.iter().filter(|&&o| span_supported(o, size, stride)).count();
            let rate = ok as f64 / n as f64;
            if rate < prev {
                monotone = false;
            }
            prev = rate;
            out.insert(
                format!("chunk_{size}_overlap_{ov}"),
                json!({
                    "chunk_tokens": size, "overlap_pct": ov, "stride": stride, "n": n,
                    "n_supported": ok, "supported_rate": rate, "withheld_rate": 1.0 - rate,
                    "analytic": if ov == 0 { json!((size - (SPAN_TOKENS - 1)) as f64 / size as f64) } else { Value::Null },
                }),
            );
        }
    }
    let mut doc = json!({"doc_tokens": DOC_TOKENS, "span_tokens": SPAN_TOKENS, "monotone_in_chunk_size": monotone});
    for (k, v) in out {
        doc[k] = v;
    }
    json!({ "citation_support": doc })
}
