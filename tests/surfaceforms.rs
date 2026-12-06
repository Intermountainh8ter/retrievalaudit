use retrievalaudit::surfaceforms::{run_surface_forms, CLASSES};

#[test]
fn deterministic() {
    assert_eq!(run_surface_forms(7, 200), run_surface_forms(7, 200));
}

#[test]
fn normalised_never_withholds() {
    let v = run_surface_forms(7, 500);
    for c in CLASSES {
        assert_eq!(v["per_class"][c]["normalised"]["false_withhold_rate"], 0.0, "{c}");
    }
}

#[test]
fn raw_tracks_analytic() {
    let v = run_surface_forms(7, 20000);
    for c in CLASSES {
        let r = v["per_class"][c]["raw"]["false_withhold_rate"].as_f64().unwrap();
        let a = v["per_class"][c]["analytic_raw"].as_f64().unwrap();
        assert!((r - a).abs() < 0.02, "{c}");
    }
}
