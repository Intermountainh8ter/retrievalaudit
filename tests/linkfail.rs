use retrievalaudit::linkfail::run_link_failure_sim;

#[test]
fn deterministic_and_recheck_reduces_loss() {
    let a = run_link_failure_sim(7, 3000);
    assert_eq!(a, run_link_failure_sim(7, 3000));
    let g = a["link_failure_sim"]["grid"].as_array().unwrap();
    assert_eq!(g.len(), 3);
    for r in g {
        assert!(
            r["lost_correct_share_one_recheck"].as_f64().unwrap()
                <= r["lost_correct_share_no_recheck"].as_f64().unwrap()
        );
    }
    let x = a["link_failure_sim"]["lost_correct_share_no_recheck_at_q_0_10"].as_f64().unwrap();
    assert!(x > 0.05 && x < 0.15);
}
