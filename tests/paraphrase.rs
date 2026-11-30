use retrievalaudit::paraphrase::run_paraphrase;

#[test]
fn zero_replacement_never_withholds() {
    let v = run_paraphrase(7, 500);
    assert_eq!(v["paraphrase_sweep"]["false_withhold_rate_at_p_0_00"], 0.0);
}

#[test]
fn metric_in_unit_interval_and_deterministic() {
    let a = run_paraphrase(7, 300);
    let b = run_paraphrase(7, 300);
    assert_eq!(a, b);
    let r = a["paraphrase_sweep"]["false_withhold_rate_at_p_0_25"].as_f64().unwrap();
    assert!((0.0..=1.0).contains(&r));
}

#[test]
fn large_sample_tracks_analytic() {
    let v = run_paraphrase(7, 20000);
    let row = &v["paraphrase_sweep"]["by_p"]["p_0_25"];
    let d = row["false_withhold_rate"].as_f64().unwrap() - row["analytic"].as_f64().unwrap();
    assert!(d.abs() < 0.02);
}
