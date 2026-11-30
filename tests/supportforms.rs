use retrievalaudit::supportforms::run_supportforms;

#[test]
fn metric_present_and_in_unit_interval() {
    let v = run_supportforms(7, 400);
    let r = v["false_withhold_rate"]["by_class"]["split_support"].as_f64().unwrap();
    assert!((0.0..=1.0).contains(&r));
}

#[test]
fn responders_are_degenerate() {
    let v = run_supportforms(7, 10);
    assert_eq!(v["responders"]["accept_all"]["false_accept_rate"], 1.0);
    assert_eq!(v["responders"]["withhold_all"]["false_withhold_rate"], 1.0);
}
