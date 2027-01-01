use village::*;
#[test]
fn a_false_report_cannot_create_a_loaf_and_a_blow_does_not_duplicate_a_turn() {
    for case in ["false", "public", "none", "hidden"] {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        w.shortage(case);
        let start = w.clock.now;
        let mut clashes = 0;
        let mut transfers = 0;
        while w
            .clock
            .entries
            .first()
            .is_some_and(|x| x.0 <= start + 3 * DAY)
        {
            let prior = w.serial;
            w.step();
            for e in w.events.iter().rev().take((w.serial - prior) as usize) {
                if matches!(e.kind.as_str(), "attack" | "threat") {
                    clashes += 1;
                    for id in [e.actor, e.target.unwrap()] {
                        assert_eq!(w.clock.entries.iter().filter(|x| x.2 == id).count(), 1);
                    }
                }
                if matches!(e.kind.as_str(), "extorted bread" | "bread theft") {
                    transfers += 1;
                    assert!(w.people[e.actor].inventory[0] > 0);
                }
            }
        }
        if matches!(case, "hidden" | "none") {
            assert_eq!((clashes, transfers), (0, 0));
        } else {
            assert!(clashes > 0 && transfers > 0);
        }
        if case == "none" {
            assert!(w.people[1..].iter().all(|p| p.health > 0 && p.health < 100));
            w.advance(4 * DAY);
            assert!(w.people[1..].iter().all(|p| p.health == 0));
        }
    }
}
