use retrievalaudit::scoregap::run_score_gap;

#[test]
fn deterministic_and_shaped() {
    let a = run_score_gap(7, 5000);
    let b = run_score_gap(7, 5000);
    assert_eq!(a, b);
    let c = &a["coverage_at_budget"];
    assert!(c["gap_minus_max_at_rho_0_90"].as_f64().is_some());
    assert!(c["by_rho"]["0_90"]["coverage_gap"].as_f64().unwrap() > 0.0);
}
