use village::*;
fn history() -> World {
    let mut w = World::new(7, 50);
    w.advance(180 * DAY + 600);
    w
}
#[test]
fn seed_seven_interrupt() {
    let mut w = history();
    w.scenario("witness");
    assert!(!w.work(2), "The apprentice just saw a killing here");
    w.advance(1);
    assert_ne!(w.people[2].activity, "work");
}
#[test]
fn incoming_worker_rechecks_on_arrival() {
    let mut w = history();
    w.scenario("discover");
    assert!(w.people[2].beliefs.is_empty());
    let journey = w.roads[1];
    w.advance(journey - 1);
    assert!(w.people[2].beliefs.is_empty());
    let before = w.people[2].coins;
    w.advance(1);
    assert_eq!(w.people[2].coins, before);
    assert!(w.work_block(2).is_some());
    assert_eq!(w.people[2].beliefs.front().unwrap().via, "body");
    assert_eq!(w.situations[&2].response.as_ref().unwrap().at, w.clock.now);
    w.check()
}

#[test]
fn clearance_leaves_personal_memory() {
    let mut w = history();
    w.scenario("witness");
    w.advance(0);
    let state = &w.situations[&2];
    let end = state.memories[0].avoid_until;
    w.advance(state.shock_until - w.clock.now + 1);
    assert!(w.clear_scene(1));
    assert!(w.work_block(2).unwrap().contains("memory"));
    w.advance(end - w.clock.now);
    w.place(0, 0);
    assert_eq!(w.work_block(2), None);
    assert!(!w.clear_scene(1));
}

#[test]
fn nearby_threat_and_group_change_the_evaluation() {
    let original = history();
    let mut responses = vec![];
    for case in ["depart", "witness", "intimidate", "group"] {
        let mut w = original.clone();
        w.scenario(case);
        w.advance(0);
        let r = w.situations[&2].response.clone().unwrap();
        assert_eq!(r.at, original.clock.now);
        assert_ne!(w.people[2].activity, "work");
        assert_eq!(w.clock.entries.iter().filter(|e| e.2 == 2).count(), 1);
        responses.push(r)
    }
    assert!(responses[0].danger < responses[1].danger && responses[1].danger < responses[2].danger);
    assert!(responses[3].allies > 0 && responses[3].danger < responses[1].danger);
    assert_ne!(responses[0].choice, responses[1].choice);
}
#[test]
fn distant_rumour_does_not_create_a_scene() {
    let mut w = history();
    w.scenario("rumour");
    w.advance(1);
    assert!(w.people[2].beliefs.is_empty());
    assert!(w.work_block(2).is_none());
    w.advance(59);
    let m = w.people[2].beliefs.front().unwrap();
    assert_eq!((m.source, m.via.as_str()), (3, "testimony"));
    assert!(w.work_block(2).is_none());
}
#[test]
fn save_during_interruption() {
    for case in STUDY {
        let mut w = history();
        w.scenario(case);
        let mut b: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for minutes in [0, 1, 59, 1380, 29 * DAY] {
            w.advance(minutes);
            b.advance(minutes);
            w.check();
            b.check();
            assert_eq!(w.hash(), b.hash(), "{case}");
        }
    }
}
#[test]
fn immediate_threat_cancels_work_even_without_a_body() {
    let mut w = history();
    w.stage(true);
    assert!(w.threaten(0, 2));
    assert!(!w.work(2));
    w.advance(0);
    let r = w.situations[&2].response.as_ref().unwrap();
    assert!(r.threatened);
    assert_ne!(r.choice, "report immediately");
    assert!(w.people[2].beliefs.is_empty());
    w.check();
}
#[test]
fn unseen_scene_cannot_block_a_remote_decision() {
    let mut a = history();
    a.stage(false);
    let mut b = a.clone();
    b.damage(Some(0), 1, 100);
    assert!(b.people[2].beliefs.is_empty());
    assert_eq!(a.work_block(2), b.work_block(2));
    assert_eq!(
        a.people[2].evaluate(9, false, 2),
        b.people[2].evaluate(9, false, 2)
    );
}
#[test]
fn recognition_requires_local_presence() {
    let mut w = history();
    w.scenario("witness");
    assert_eq!(w.people[2].activity, "interrupted");
    w.advance(0);
    w.clear_scene(1);
    w.advance(4 * DAY);
    w.place(2, 1);
    assert!(w.work_block(2).unwrap().contains("recognise"));
    w.place(0, 0);
    assert_eq!(w.work_block(2), None);
}
