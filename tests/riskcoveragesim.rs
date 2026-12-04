use retrievalaudit::riskcoveragesim::run_risk_coverage_sim;

#[test]
fn deterministic_and_tuned_to_equal_risk_at_90() {
    let a = run_risk_coverage_sim(7, 20000);
    let b = run_risk_coverage_sim(7, 20000);
    assert_eq!(a, b);
    let r = &a["risk_coverage_sim"];
    assert!(r["risk_gap_at_90_abs"].as_f64().unwrap() < 0.002);
    assert!(r["aurc_gap_abs"].as_f64().unwrap() >= 0.0);
    assert_eq!(r["grid_50_100"].as_array().unwrap().len(), 51);
}
