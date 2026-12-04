use retrievalaudit::withholdfloor::run_withhold_floor_sim;

#[test]
fn deterministic_and_floor_properties() {
    let a = run_withhold_floor_sim(7, 5000);
    assert_eq!(a, run_withhold_floor_sim(7, 5000));
    let m = &a["withhold_floor"];
    assert_eq!(m["grid"].as_array().unwrap().len(), 8);
    let fw = m["false_withhold_share_at_reject_0_30"].as_f64().unwrap();
    assert!(fw > 0.25 && fw < 0.35);
    assert_eq!(m["always_withhold_lowest_unsupported_delivered"], true);
    assert_eq!(m["always_withhold_net_below_verifiers_reject_le_0_50"], true);
    let g = m["grid"].as_array().unwrap();
    assert_eq!(g[0]["false_withhold_share"].as_f64().unwrap(), 0.0);
}
