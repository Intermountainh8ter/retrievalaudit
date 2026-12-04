use retrievalaudit::fdrsim::run_fdr_sim;

#[test]
fn deterministic_and_shaped() {
    let a = run_fdr_sim(7, 3000);
    let b = run_fdr_sim(7, 3000);
    assert_eq!(a, b);
    let f = &a["fdr_sim"];
    let fdp = f["bh_kept_false_discovery_proportion"].as_f64().unwrap();
    assert!((0.0..=0.10).contains(&fdp));
    assert!(f["answer_level_kept_share_of_supported"].as_f64().unwrap() <= 1.0);
    assert!(f["bh_kept_sentences"].as_u64().unwrap() > 0);
}
