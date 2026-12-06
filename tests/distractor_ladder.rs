use retrievalaudit::distractorladder::run_distractor_ladder;

#[test]
fn deterministic_zero_rung_and_increasing() {
    let a = run_distractor_ladder(7, 5000);
    assert_eq!(a, run_distractor_ladder(7, 5000));
    let l = &a["ladder"];
    assert_eq!(l["by_rung"]["d0"]["distractor_citation_rate"].as_f64().unwrap(), 0.0);
    assert!(l["strictly_increasing"].as_bool().unwrap());
    let r = l["distractor_citation_rate_at_max_rung"].as_f64().unwrap();
    assert!(r < l["random_floor_at_max_rung"].as_f64().unwrap());
}
