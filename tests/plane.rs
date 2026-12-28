use village::*;
fn setup() -> World {
    let mut w = World::new(7, 50);
    w.advance(180 * DAY + 600);
    w.stage(true);
    assert_eq!(w.plane.location, Location::Using { actor: 1 });
    w
}
#[test]
fn drop_discover_and_inherit_once() {
    let mut w = setup();
    assert!(w.damage(Some(0), 1, 100));
    let floor = Location::Floor {
        site: 1,
        station: 1,
    };
    assert_eq!(w.plane.location, floor);
    assert_eq!(w.plane.owner, 1);
    assert_eq!(w.plane.log.back().unwrap().3, w.bodies[0].cause);
    assert!(!w.pick_plane(1));
    w.observe(2);
    assert_eq!(w.plane.found, Some(2));
    let heir = w.bodies[0].heir.unwrap();
    assert_eq!(w.plane.owner, heir);
    assert_eq!(w.plane.location, floor);
    let count = w.plane.changes;
    w.observe(2);
    assert_eq!(count, w.plane.changes);
    assert!(w.pick_plane(0));
    assert_ne!(w.plane.owner, 0);
    assert_eq!(w.plane.holder(), Some(0));
    w.check()
}
#[test]
fn bench_lock_protects_wages_and_output() {
    let mut w = setup();
    let before = (w.output[1], w.people[2].coins, w.treasury);
    assert!(!w.work(2));
    assert!(!w.pick_plane(0));
    assert_eq!(before, (w.output[1], w.people[2].coins, w.treasury));
    assert!(w.set_plane(1, true));
    assert!(w.work(2));
    assert_eq!(before.0 + 2, w.output[1]);
    assert_eq!(w.plane.holder(), Some(2));
    assert!(!w.toggle_door());
    assert!(w.damage(Some(0), 2, 25));
    assert_eq!(
        w.plane.location,
        Location::Floor {
            site: 1,
            station: 2
        }
    );
    assert!(w.toggle_door());
    assert!(!w.pick_plane(0));
    w.check()
}
#[test]
fn floor_does_not_follow_the_person_who_dropped_it() {
    let mut w = setup();
    assert!(w.set_plane(1, true));
    assert!(w.pick_plane(0));
    w.player("go 0");
    assert_eq!(w.plane.holder(), Some(0));
    assert!(!w.set_plane(0, true));
    assert!(w.set_plane(0, false));
    let anchor = w.floor_anchor().unwrap();
    w.player("go 1");
    assert_eq!(anchor, w.floor_anchor().unwrap());
    assert!(!w.pick_plane(0));
    let mut b: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for x in [&mut w, &mut b] {
        x.advance(7 * DAY);
        x.check();
    }
    assert_eq!(w.hash(), b.hash());
}
#[test]
fn shut_door_preserves_unknown_floor_object() {
    let mut w = setup();
    assert!(w.toggle_door());
    w.damage(Some(0), 1, 100);
    w.observe(2);
    assert_eq!(w.plane.found, None);
    let before = w.hash();
    assert!(!w.pick_plane(2));
    assert_eq!(w.hash(), before);
    assert!(w.pick_plane(0));
    w.observe(0);
    assert_eq!(w.plane.holder(), Some(0));
    assert_eq!(w.plane.owner, 1);
    w.observe(2);
    assert!(w.toggle_door());
    w.observe(2);
    assert_ne!(w.plane.owner, 1);
    assert_eq!(w.plane.holder(), Some(0));
}
