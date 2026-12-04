use retrievalaudit::unanswerable_sweep::run_unanswerable_sweep;

#[test]
fn deterministic_and_shaped() {
    let a = run_unanswerable_sweep(7, 1000);
    let b = run_unanswerable_sweep(7, 1000);
    assert_eq!(a, b);
    let s = &a["unanswerable_sweep"]["by_share"];
    assert!(s["0.05"]["false_share_of_withholds"].as_f64().unwrap()
        > s["0.50"]["false_share_of_withholds"].as_f64().unwrap());
    assert_eq!(s["0.50"]["n_unanswerable"], 500);
}
