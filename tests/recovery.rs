use village::*;
fn setup(case: &str) -> World {
    let mut w = World::new(7, 50);
    w.advance(DAY * 180 + 600);
    w.stage_missing_tool(case);
    w.check();
    w
}
#[test]
fn no_remote_tracking_and_checked_return() {
    let mut lost = setup("lost");
    let mut held = setup("missing");
    for w in [&mut lost, &mut held] {
        w.advance(11);
        w.check()
    }
    assert_eq!(
        serde_json::to_value(&lost.planning.plans[&2]).unwrap(),
        serde_json::to_value(&held.planning.plans[&2]).unwrap()
    );
    let mut replay: World = serde_json::from_slice(&serde_json::to_vec(&lost).unwrap()).unwrap();
    for w in [&mut lost, &mut replay] {
        w.advance(70);
        w.check();
        assert_eq!(w.planning.plans[&2].recovered, 1);
    }
    assert_eq!(lost.hash(), replay.hash());
    held.advance(70);
    assert_eq!(held.plane.holder(), Some(0));
    let plan = &held.planning.plans[&2];
    assert_eq!(plan.bought + plan.labour, 1);
}
#[test]
fn request_needs_consent_and_preserves_title() {
    let mut w = setup("lender");
    w.people[3].tie(2).trust = 90;
    w.people[2].tie(3).trust = 90;
    let mut denied = w.clone();
    denied.people[3].tie(2).trust = 0;
    w.advance(10);
    denied.advance(10);
    assert_eq!(w.plane.holder(), Some(2));
    assert_eq!(w.plane.owner, 1);
    assert_eq!(denied.plane.holder(), Some(3));
    assert_eq!(denied.planning.plans[&2].borrowed, 0);
}
#[test]
fn danger_preempts_search() {
    let mut w = setup("missing");
    w.place(0, 1);
    assert!(w.threaten(0, 2));
    w.advance(0);
    assert_eq!(w.planning.plans[&2].phase, Phase::Idle);
    assert!(w.situations[&2].response.is_some());
    w.check();
}
#[test]
fn testimony_goes_stale_and_the_worker_replans() {
    let mut w = setup("missing");
    w.place(0, 5);
    w.place(3, 5);
    w.people[3].activity = "present".into();
    w.observe(3);
    assert_eq!(w.planning.sightings[&3].site, 5);
    w.place(3, 1);
    w.clock.cancel(3);
    w.clock.add(w.clock.now + 120, 3);
    w.people[3].tie(2).trust = 80;
    w.people[2].tie(3).trust = 80;
    w.people[2].traits[9] = 100;
    w.advance(18);
    assert_eq!(w.people[2].destination, Some(5));
    w.place(0, 10);
    w.advance(w.roads[1] + w.roads[5]);
    assert_eq!(w.people[2].destination, Some(0));
    assert!(w.planning.plans[&2].lead.is_none());
    assert!(
        w.planning.plans[&2]
            .trace
            .iter()
            .any(|(_, t)| t.contains("Lead failed"))
    );
    w.check();
}

#[test]
fn replacement_is_paid_consumable_and_does_not_move_the_plane() {
    for coins in [0, 100] {
        let mut w = setup("missing");
        w.people[2].traits[8] = 100;
        w.people[2].traits[9] = 0;
        w.people[2].coins = coins;
        w.people[2].hunger = 10;
        w.advance(75);
        let plan = &w.planning.plans[&2];
        assert_eq!(plan.bought, u64::from(coins > 0));
        assert_eq!(plan.labour, u64::from(coins == 0));
        assert_eq!(plan.kits, 0);
        assert_eq!(w.planning.kit_user, (coins > 0).then_some(2));
        assert_eq!(w.plane.holder(), Some(0));
        w.check();
    }
}
