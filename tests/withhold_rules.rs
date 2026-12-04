use retrievalaudit::withhold_rules::run_withhold_rules;

#[test]
fn deterministic_and_ordered() {
    let a = run_withhold_rules(7, 2000);
    assert_eq!(a, run_withhold_rules(7, 2000));
    let w = &a["withhold_rules"];
    let b = w["binary"]["false_withhold_rate"].as_f64().unwrap();
    let t = w["three_way"]["false_withhold_rate"].as_f64().unwrap();
    assert!(t < b);
    assert!(w["missed_unsupported_gap"].as_f64().unwrap() > 0.0);
}
