use retrievalaudit::ppvsim::run_ppv_sim;

#[test]
fn deterministic_and_two_check_lower() {
    let a = run_ppv_sim(7, 50000);
    let b = run_ppv_sim(7, 50000);
    assert_eq!(a, b);
    let s = a["single_check"]["false_withhold_share_at_low_base_rate"].as_f64().unwrap();
    let t = a["two_check"]["false_withhold_share_at_low_base_rate"].as_f64().unwrap();
    assert!(t < s);
    assert!((0.7..0.95).contains(&s));
    assert_eq!(a["ppv_sim"]["grid"].as_array().unwrap().len(), 7);
}
