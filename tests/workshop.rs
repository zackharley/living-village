use village::*;
fn calm() -> World {
    let mut w = World::new(7, 50);
    w.advance(180 * DAY + 600);
    w.stage(true);
    w
}
#[test]
fn split_evidence_and_escape() {
    let mut w = calm();
    let mut shut = w.clone();
    assert!(shut.toggle_door());
    assert!(!shut.transfer(0, 2, false));
    assert_eq!(shut.trip_minutes(2, 16), w.trip_minutes(2, 16) + 6);
    for branch in [&mut w, &mut shut] {
        assert!(branch.damage(Some(0), 1, 100));
        branch.advance(0);
        branch.check();
    }
    assert_eq!(w.people[2].beliefs[0].suspect, Some(0));
    assert_eq!(w.people[2].activity, "flee");
    assert!(!w.toggle_door());
    assert!(shut.people[2].beliefs.is_empty());
    assert!(shut.situations[&2].noise.is_some());
    assert!(shut.situations[&2].memories.is_empty());
    assert!(
        !shut.situations[&2]
            .response
            .as_ref()
            .unwrap()
            .suspect_present
    );
    let mut replay: World = serde_json::from_slice(&serde_json::to_vec(&shut).unwrap()).unwrap();
    for branch in [&mut shut, &mut replay] {
        branch.advance(DAY);
        branch.check()
    }
    assert_eq!(shut.hash(), replay.hash());
}
#[test]
fn opening_a_door_does_not_recreate_the_attack() {
    let mut w = calm();
    w.toggle_door();
    w.damage(Some(0), 1, 100);
    w.observe(2);
    assert!(w.people[2].beliefs.is_empty());
    assert!(w.toggle_door());
    w.observe(2);
    assert_eq!(w.people[2].beliefs[0].via, "body");
}

#[test]
fn distance_limits_a_muffled_crash() {
    let mut w = calm();
    w.place(7, 1);
    w.people[7].activity = "sleep".into();
    assert!(w.toggle_door());
    assert!(w.damage(Some(0), 1, 100));
    assert!(w.people[7].beliefs.is_empty());
    assert!(w.situations.get(&7).is_none_or(|s| s.noise.is_none()));
    assert!(w.situations[&2].noise.is_some());
}
