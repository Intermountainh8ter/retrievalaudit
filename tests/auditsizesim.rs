use retrievalaudit::auditsizesim::run_audit_size_sim;

#[test]
fn deterministic_and_shortfall_falls_with_n() {
    let a = run_audit_size_sim(7, 600, 20000);
    let b = run_audit_size_sim(7, 600, 20000);
    assert_eq!(a, b);
    let s50 = a["summary"]["realised_recall_shortfall_rate_at_n50"].as_f64().unwrap();
    let s500 = a["summary"]["realised_recall_shortfall_rate_at_n500"].as_f64().unwrap();
    assert!((0.3..0.65).contains(&s50));
    assert!(s500 < s50);
    let g = a["audit_size_sim"]["grid"].as_array().unwrap();
    assert_eq!(g.len(), 6);
    let w: Vec<f64> = g.iter().map(|r| r["clopper_pearson_width"].as_f64().unwrap()).collect();
    assert!(w.windows(2).all(|p| p[1] < p[0]));
}
