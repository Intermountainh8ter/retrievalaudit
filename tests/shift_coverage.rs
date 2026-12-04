use retrievalaudit::shiftcoverage::run_shift_coverage;

#[test]
fn deterministic_and_shaped() {
    let a = run_shift_coverage(7, 5000);
    let b = run_shift_coverage(7, 5000);
    assert_eq!(a, b);
    let s = &a["shift"];
    assert!(s["gap_at_delta_1_00"].as_f64().unwrap() > s["gap_at_delta_0_00"].as_f64().unwrap());
    assert!(s["by_delta"]["0_50"]["n_accepted"].as_u64().unwrap() > 0);
}
