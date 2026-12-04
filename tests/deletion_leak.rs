use retrievalaudit::deletion_leak::run_deletion_leak_sim;

#[test]
fn deterministic_and_path_audit_sees_leak() {
    let a = run_deletion_leak_sim(7, 2000);
    assert_eq!(a, run_deletion_leak_sim(7, 2000));
    assert_eq!(a["deletion_leak_sim"]["grid"].as_array().unwrap().len(), 5);
    for r in a["deletion_leak_sim"]["grid"].as_array().unwrap() {
        assert_eq!(r["result_audit_flag_rate"].as_f64().unwrap(), 0.0);
    }
    assert!(a["summary"]["touch_rate_minus_result_rate_at_f_0_70"].as_f64().unwrap() > 0.9);
}
