use retrievalaudit::claimlength::run_claim_length;

#[test]
fn deterministic_and_close_to_binomial() {
    let a = run_claim_length(7, 2000);
    assert_eq!(a, run_claim_length(7, 2000));
    let c = &a["claim_length"]["by_length"];
    let a4 = c["l4"]["analytic"].as_f64().unwrap();
    let a8 = c["l8"]["analytic"].as_f64().unwrap();
    assert!((a4 - (1.0 - 0.9f64.powi(4))).abs() < 1e-12);
    assert!((a8 - 0.18690).abs() < 1e-4);
    for k in ["l4", "l8", "l16", "l32", "l64"] {
        let r = c[k]["false_withhold_rate"].as_f64().unwrap();
        assert!((r - c[k]["analytic"].as_f64().unwrap()).abs() < 0.04, "{k}");
    }
}
