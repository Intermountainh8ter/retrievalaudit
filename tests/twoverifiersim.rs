use retrievalaudit::twoverifiersim::run_two_verifier_sim;

#[test]
fn deterministic_and_either_keeps_fewer_unsupported() {
    let a = run_two_verifier_sim(7, 50000);
    let b = run_two_verifier_sim(7, 50000);
    assert_eq!(a, b);
    let g = a["union_minus_intersection"]["kept_unsupported_rate_gap"].as_f64().unwrap();
    assert!(g < 0.0);
    assert_eq!(a["two_verifier_sim"]["grid"].as_array().unwrap().len(), 3);
    assert!(a["union_minus_intersection"]["either_withholds_more_supported_at_every_corr"].as_bool().unwrap());
}
