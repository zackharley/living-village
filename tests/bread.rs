//! Small checks independent of the long-run village outcomes.
use village::*;

fn village() -> World {
    let mut w = World::archived_opening(53, true);
    w.advance(0);
    w.begin_survival("ordinary");
    w.enable_justice();
    w.inhabit("village");
    w.boundary = Some(Box::default());
    w.productive();
    w.livelihoods();
    w
}

#[test]
fn mid_interruption_reload_retains_reports_and_does_not_change_the_future() {
    let mut w = village();
    w.advance(3 * DAY);
    let b = w.living_book().unwrap();
    assert!(b.diaries.iter().any(|d| d.started.is_some()));
    assert!(b.diaries.iter().any(|d| d.last_choice.is_some()));
    let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for state in [&mut w, &mut copy] {
        state.advance(8 * DAY);
        state.check();
    }
    assert!(
        w.living_book()
            .unwrap()
            .diaries
            .iter()
            .all(|d| d.days.len() <= 8)
    );
    assert_eq!(
        serde_json::to_vec(&w).unwrap(),
        serde_json::to_vec(&copy).unwrap()
    );
}

#[test]
fn one_export_order_cannot_fund_two_shifts() {
    let mut w = World::new(53, 50);
    w.inhabit("village");
    w.productive();
    w.livelihoods();
    w.boundary = Some(Box::default());
    let t = w.clock.now;
    w.boundary.as_mut().unwrap().buyers[0] = Some(Offer::new(Some(1), 6, 0, t, None));
    w.stock[0] = 500;
    w.treasury = 20;
    w.place(1, 9);
    w.people[1].job = 0;
    w.people[1].employer = None;
    let s = w.society.as_mut().unwrap();
    s.wood_waiting = 2;
    s.flour_waiting = 0;
    let opening = w.accounts().0;
    assert!(!w.work(1));
    assert_eq!(w.accounts().0, opening);
    w.society.as_mut().unwrap().flour_waiting = 2;
    assert!(w.work(1));
    assert!(!w.work(1));
    assert_eq!(w.accounts().0, opening + 6);
    assert_eq!(w.society.as_ref().unwrap().wood_waiting, 1);
    assert_eq!(w.boundary.as_ref().unwrap().exports[0], 1);
}

#[test]
fn empty_and_too_expensive_are_distinct() {
    let mut w = World::new(7, 50);
    w.inhabit("village");
    w.productive();
    w.livelihoods();
    w.place(2, 0);
    w.people[2].coins = 0;
    w.stock[0] = 1;
    assert!(!w.buy(2, 0));
    w.stock[0] = 0;
    assert!(!w.buy(2, 0));
    let b = w.living_book().unwrap();
    assert_eq!((b.empty, b.unaffordable, b.sales, b.revenue), (1, 1, 0, 0));
}
