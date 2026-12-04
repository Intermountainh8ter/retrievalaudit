use retrievalaudit::linkmulti::run_link_multi_sim;

#[test]
fn deterministic_and_lenient_below_strict() {
    let a = run_link_multi_sim(7, 3000);
    assert_eq!(a, run_link_multi_sim(7, 3000));
    let m = &a["link_multi_sim"];
    assert_eq!(m["grid"].as_array().unwrap().len(), 50);
    for r in m["grid"].as_array().unwrap() {
        assert!(r["lenient_withhold_share"].as_f64().unwrap() <= r["strict_withhold_share"].as_f64().unwrap());
    }
    let x = m["strict_withhold_share_at_q_0_10_n_5"].as_f64().unwrap();
    assert!(x > 0.3 && x < 0.5);
    assert_eq!(m["strict_monotone_nondecreasing"], true);
}
