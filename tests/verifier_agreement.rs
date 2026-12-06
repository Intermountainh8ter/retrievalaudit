use retrievalaudit::verifieragreement::run_verifier_agreement;

#[test]
fn deterministic_and_agreement_below_one() {
    let a = run_verifier_agreement(7, 5000);
    assert_eq!(a, run_verifier_agreement(7, 5000));
    let m = &a["negative_agreement"];
    let g = m["0.5"]["agreement"].as_f64().unwrap();
    assert!(g > 0.35 && g < 0.6);
    let ci = m["0.5"]["ci95"].as_array().unwrap();
    assert!(ci[0].as_f64().unwrap() <= g && g <= ci[1].as_f64().unwrap());
    assert!(m["0.1"]["agreement"].as_f64().unwrap() < 0.9);
}
