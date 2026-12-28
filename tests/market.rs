use village::*;

fn queue(case: &str) -> World {
    let mut w = World::new(7, 50);
    w.advance(180 * DAY + 600);
    w.stage_market(case);
    w.check();
    w
}
fn cash(w: &World) -> i64 {
    w.people.iter().map(|p| p.coins).sum::<i64>() + w.treasury - w.export_income
}
#[test]
fn one_offer_in_ticket_order() {
    for case in ["job_race", "kit_race"] {
        for (first, last) in [(2, 5), (5, 2)] {
            let mut w = queue(case);
            let money = cash(&w);
            for i in [first, last] {
                w.clock.cancel(i);
                w.clock.add(w.clock.now + 1, i);
            }
            w.advance(1);
            assert_eq!(w.stock[9], 0);
            let kit = case == "kit_race";
            assert_eq!(w.planning.plans[&first].bought, u64::from(kit));
            assert_eq!(w.planning.plans[&last].bought, 0);
            assert_eq!(
                w.planning.market.last_job,
                Some((w.clock.now, if kit { last } else { first }))
            );
            assert_eq!(
                w.planning.plans[&first].labour + w.planning.plans[&last].labour,
                1
            );
            assert!(!w.job_open());
            assert_eq!(cash(&w), money);
            w.advance(119);
            assert!(w.job_open());
            w.check()
        }
    }
}
#[test]
fn trust_changes_allocation_and_payroll_settles_once() {
    let mut w = queue("credit");
    let mut denied = queue("refused");
    let money = cash(&w);
    w.advance(5);
    assert_eq!(w.people[3].coins, 9);
    let (lender, cause) = w.planning.market.advances[&5];
    assert_eq!(lender, 3);
    assert_eq!(w.people[5].coins, 0);
    let mut replay: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for world in [&mut w, &mut replay] {
        world.advance(25);
        assert_eq!(world.planning.plans[&5].recovered, 1);
        assert_eq!(world.planning.plans[&2].labour, 1);
        assert_eq!(world.people[3].coins, 10);
        assert_eq!(world.people[3].trust(5), 83);
        assert!(world.planning.market.advances.is_empty());
        assert!(
            world
                .events
                .iter()
                .any(|e| e.kind == "repaid tool advance" && e.parents == [cause])
        );
        assert!(world.work(5));
        assert_eq!(world.people[3].coins, 10);
        assert_eq!(cash(world), money);
        world.check();
    }
    assert_eq!(w.hash(), replay.hash());
    denied.advance(30);
    assert_eq!(denied.planning.plans[&5].labour, 1);
    assert_eq!(denied.planning.plans[&2].recovered, 1);
    assert_eq!(denied.people[3].coins, 10);
}
#[test]
fn no_remote_credit_or_payment_after_death() {
    let mut remote = queue("credit");
    remote.place(3, 1);
    remote.advance(5);
    assert!(remote.planning.market.advances.is_empty());
    assert_eq!(remote.people[3].coins, 10);
    for v in [3, 5] {
        let mut w = queue("credit");
        w.advance(5);
        assert!(w.damage(None, v, 100));
        assert!(w.planning.market.advances.is_empty());
        w.advance(60);
        assert!(!w.events.iter().any(|e| e.kind == "repaid tool advance"));
        w.check();
    }
}
#[test]
fn worn_hammer_triggers_real_market_trip() {
    let mut w = World::new(7, 50);
    w.people[5].job = 2;
    w.people[5].inventory[9] = 0;
    w.people[5].coins = 20;
    w.people[5].plan = 2;
    w.place(5, 2);
    for _ in 0..HAMMER_LIFE {
        assert!(w.work(5));
    }
    let iron = w.output[2];
    assert!(!w.work(5));
    assert_eq!(iron, w.output[2]);
    w.place(5, 0);
    let cost = w.travel(5, 2);
    w.clock.cancel(5);
    w.clock.add(cost, 5);
    w.advance(cost);
    assert_eq!(w.people[5].destination, Some(0));
    w.advance(cost * 2);
    assert_eq!(w.planning.plans[&5].recovered, 1);
    assert_eq!(w.planning.market.wear[&5], 1);
    assert_eq!(w.output[2], iron + 2);
    w.check();
}

#[test]
fn advance_waits_for_net_wages() {
    let mut w = queue("credit");
    w.advance(5);
    w.people[5].employer = Some(1);
    w.people[5].debt = 1;
    w.advance(10);
    assert_eq!(w.people[5].coins, 0);
    assert_eq!(w.people[3].coins, 9);
    assert!(w.planning.market.advances.contains_key(&5));
    assert!(w.work(5));
    assert_eq!(w.people[3].coins, 10);
    assert_eq!(w.planning.plans[&5].repaid, 1);
    assert!(w.planning.market.advances.is_empty());
    w.check();
}
