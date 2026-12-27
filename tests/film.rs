use std::process::Command;

#[test]
fn bundled_film_matches_the_headless_witness_scenario() {
    let result = Command::new(env!("CARGO_BIN_EXE_village"))
        .args(["film", "7"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert_eq!(
        result.stdout.as_slice(),
        include_bytes!("../visual/seed7.json")
    );
    let film: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let frames = film["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 76);
    for (minute, site) in [(0, 1), (36, 16), (61, 10)] {
        assert_eq!(frames[minute][2][0], site);
    }
    assert!(film["events"].as_array().unwrap().iter().any(|e| {
        e["kind"] == "report" && e["actor"] == 2 && e["target"] == 0 && e["at"] == 180 * 1440 + 661
    }));
}
