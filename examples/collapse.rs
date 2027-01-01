//! M71. Matched bread trials. No policy changes in the live game.
use village::*;
fn main() {
    println!(
        "seed,case,day,alive,foresters,bakers,harvests,wood,exports,boards,fuel_used,wood_market,wood_bakery,flour_bakery,baked,bread_exports,meals,stall,first_empty_minute,first_death_minute"
    );
    for seed in [7, 2, 53, 9, 44, 0, 1, 3, 4, 5] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        base.boundary = Some(Box::default());
        base.productive();
        base.livelihoods();
        for case in [
            "ordinary",
            "slow",
            "reserve",
            "cart",
            "retain",
            "restore10",
            "restore20",
            "hold",
            "hold_reserve",
        ] {
            let mut w = base.clone();
            let start = w.clock.now;
            let c = w.production.as_mut().unwrap();
            if case != "ordinary" {
                c.resources.get_mut("woodland").unwrap().daily = 5;
            }
            if case.starts_with("hold") {
                for (i, p) in w.people.iter().enumerate().skip(1) {
                    if p.job == 7 {
                        c.workers[i].next_change = start + 61 * DAY;
                    }
                }
            }
            if case == "reserve" || case == "hold_reserve" {
                c.recipes
                    .get_mut("boards")
                    .unwrap()
                    .reserve
                    .insert("wood".into(), 10);
            }
            if case == "cart" {
                w.book_mut().unwrap().cart_interval = 60;
            }
            if case == "retain" {
                w.boundary.as_mut().unwrap().buyers[7] =
                    Some(Offer::new(Some(0), 1, DAY, start, None));
            }
            let mut empty = None;
            let mut death = None;
            let workers = |w: &World, j| {
                w.people[1..]
                    .iter()
                    .filter(|p| p.health > 0 && p.job == j)
                    .count()
            };
            for day in 1..=60 {
                if (case == "restore10" && day == 11) || (case == "restore20" && day == 21) {
                    w.production
                        .as_mut()
                        .unwrap()
                        .resources
                        .get_mut("woodland")
                        .unwrap()
                        .daily = 20;
                }
                for _ in 0..24 {
                    w.advance(60);
                    if w.stock[0] == 0 {
                        empty.get_or_insert(w.clock.now - start);
                    }
                    if w.people[1..].iter().any(|p| p.health == 0) {
                        death.get_or_insert(w.clock.now - start);
                    }
                }
                if day % 5 != 0 {
                    continue;
                }
                w.check();
                let c = w.production.as_ref().unwrap();
                let b = w.boundary.as_ref().unwrap();
                let s = w.society.as_ref().unwrap();
                let alive = w.people[1..].iter().filter(|p| p.health > 0).count();
                let wood = w.output[7] - base.output[7];
                assert_eq!(
                    w.accounts().1[7],
                    base.accounts().1[7] + wood as i64
                        - b.exports[7]
                        - c.consumed[7]
                        - b.ingredients[7]
                );
                println!(
                    "{seed},{case},{day},{alive},{},{},{},{wood},{},{},{},{},{},{},{},{},{},{},{},{}",
                    workers(&w, 7),
                    workers(&w, 0),
                    c.resources["woodland"].taken,
                    b.exports[7],
                    c.consumed[7],
                    b.ingredients[7],
                    w.stock[7],
                    s.wood_waiting,
                    s.flour_waiting,
                    w.output[0] - base.output[0],
                    b.exports[0],
                    b.meals,
                    w.stock[0],
                    empty.unwrap_or_default(),
                    death.unwrap_or_default()
                );
            }
        }
    }
}
