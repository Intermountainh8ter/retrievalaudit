use retrievalaudit::chunksupport::{run_chunk_support, span_supported};

#[test]
fn span_geometry() {
    assert!(span_supported(0, 64, 64));
    assert!(span_supported(56, 64, 64));
    assert!(!span_supported(57, 64, 64));
    assert!(span_supported(57, 64, 48));
    assert!(span_supported(2040, 64, 64));
}

#[test]
fn deterministic_and_monotone() {
    let a = run_chunk_support(7, 400);
    assert_eq!(a, run_chunk_support(7, 400));
    assert_eq!(a["citation_support"]["monotone_in_chunk_size"], true);
}

#[test]
fn overlap_25_full_support_at_64() {
    let v = run_chunk_support(7, 1000);
    assert_eq!(v["citation_support"]["chunk_64_overlap_25"]["supported_rate"], 1.0);
}

#[test]
fn large_sample_tracks_analytic() {
    let v = run_chunk_support(7, 20000);
    let r = v["citation_support"]["chunk_64_overlap_0"]["supported_rate"].as_f64().unwrap();
    assert!((r - 57.0 / 64.0).abs() < 0.02);
}
