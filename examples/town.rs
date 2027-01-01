//! One row per elapsed day. Identical pre-experiment snapshots per seed.
use std::collections::BTreeSet;
use village::*;
fn main() {
    let deaths = std::env::args().any(|s| s == "--deaths");
    let linked = std::env::args().any(|s| s == "--linked");
    if linked {
        println!(
            "seed,case,rules,alive,labour,pantry,loans,family_coins,aid,closed,shifts,loaves,boards,person41_health,person41_labour,person41_shifts,person41_hungry,dead"
        );
    } else if deaths {
        println!(
            "seed,case,day,person,trade,hunger,cash,carried,market,price,completed,refused,last_week_hungry,empty,unaffordable"
        );
    } else {
        println!(
            "seed,case,day,alive,meals,loaves,boards,bakers,carpenters,hired,refused,shifts,closed,conversion,site,manager,staff,cash,sales,materials,pay,overhead,rent,profit,external"
        );
    }
    for seed in [7, 2, 53, 9, 44, 0, 1, 3, 4, 5] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        for rules in if linked { 0..4 } else { 0..1 } {
            for case in ["legacy", "town", "premium", "shock"] {
                if linked && case == "legacy" {
                    continue;
                }
                let mut w = base.clone();
                if case == "legacy" {
                    w.inhabit("village");
                    w.boundary = Some(Box::default());
                    w.productive();
                    w.livelihoods();
                    w.enable_skills(Mode::Combined);
                    w.open_bakery();
                    w.start_firms(true, true);
                } else {
                    w.start_archived_town(if case == "premium" || case == "shock" {
                        6
                    } else {
                        1
                    });
                }
                if linked {
                    let a = w.town.as_mut().unwrap();
                    a.community = rules & 1 != 0;
                    a.independent_labour = rules & 2 != 0;
                }
                let mut hungry = 0;
                let (money, goods) = w.accounts();
                let money = money + w.town.as_ref().map_or(0, |a| a.external);
                let start = w.clock.now;
                let mut evidence = vec![std::collections::VecDeque::new(); w.people.len()];
                for day in 1..=60 {
                    if case == "shock" && day == 11 {
                        w.boundary.as_mut().unwrap().buyers[1] =
                            Some(Offer::new(None, 1, DAY, 0, None));
                    }
                    let mut workers = [BTreeSet::new(), BTreeSet::new()];
                    while let Some(&(_, _, i)) =
                        w.clock.entries.first().filter(|x| x.0 <= start + day * DAY)
                    {
                        let before = w.output;
                        let p = &w.people[i];
                        let vital = (
                            p.health,
                            p.hunger,
                            p.coins,
                            p.inventory[0],
                            w.stock[0],
                            w.price(0),
                        );
                        if p.hunger >= 100 && p.inventory[0] == 0 {
                            if i == 41 && p.health > 0 {
                                hungry += 1;
                            }
                            let a = &mut evidence[i];
                            a.push_back((
                                w.clock.entries.first().unwrap().0,
                                vital.4 == 0,
                                p.coins < vital.5,
                            ));
                            while a.front().is_some_and(|e| e.0 + 7 * DAY < w.clock.now) {
                                a.pop_front();
                            }
                        }
                        w.step();
                        if deaths && vital.0 > 0 && w.people[i].health == 0 {
                            let p = &w.people[i];
                            let m = &w.town.as_ref().unwrap().minds[i];
                            let a = &evidence[i];
                            println!(
                                "{seed},{case},{day},{},{},{},{},{},{},{},{},{},{},{},{}",
                                p.name,
                                JOBS[p.job],
                                vital.1,
                                vital.2,
                                vital.3,
                                vital.4,
                                vital.5,
                                m.shifts,
                                m.refused,
                                a.len(),
                                a.iter().filter(|e| e.1).count(),
                                a.iter().filter(|e| e.2).count()
                            );
                        }
                        for g in 0..2 {
                            if w.output[g] > before[g] {
                                workers[g].insert(i);
                            }
                        }
                    }
                    w.advance(start + day * DAY - w.clock.now);
                    w.check();
                    let b = w.boundary.as_ref().unwrap();
                    let s = w.society.as_ref().unwrap();
                    let c = w.production.as_ref().unwrap();
                    let (cash, end) = w.accounts();
                    let external = w.town.as_ref().map_or(0, |a| a.external);
                    assert_eq!(
                        cash,
                        money + b.receipts.iter().sum::<i64>() - s.imports / 2 * 3 - external
                    );
                    for g in 0..12 {
                        let used = b.ingredients[g]
                            + c.consumed[g]
                            + match g {
                                0 => b.meals - s.imports,
                                9 => b.tools_used,
                                _ => 0,
                            };
                        assert_eq!(
                            end[g],
                            goods[g] + (w.output[g] - base.output[g]) as i64 - used - b.exports[g],
                            "day {day} good {g}"
                        );
                    }
                    if deaths {
                        continue;
                    }
                    let alive = w.people[1..].iter().filter(|p| p.health > 0).count();
                    if linked {
                        let a = w.town.as_ref().unwrap();
                        if seed == 7 && rules == 3 && matches!(day, 2 | 4 | 8 | 60) {
                            eprintln!("{case} {day} {}", a.visual(w.clock.now, 1));
                        }
                        if day == 60 {
                            let dead = w
                                .people
                                .iter()
                                .enumerate()
                                .skip(1)
                                .filter(|(_, p)| p.health == 0)
                                .map(|(_, p)| p.name.clone())
                                .collect::<Vec<_>>()
                                .join(" | ");
                            println!(
                                "{seed},{case},{rules},{alive},{},{},{},{},{},{},{},{},{},{},{},{},{},{dead}",
                                w.planning.plans.values().map(|p| p.labour).sum::<u64>(),
                                s.shared,
                                s.issued,
                                a.support,
                                s.aid,
                                a.ended,
                                a.minds.iter().map(|m| m.shifts).sum::<u64>(),
                                w.output[0] - base.output[0],
                                w.output[1] - base.output[1],
                                w.people[41].health,
                                w.planning.plans.get(&41).map_or(0, |p| p.labour),
                                a.minds[41].shifts,
                                hungry
                            );
                        }
                        continue;
                    }
                    print!(
                        "{seed},{case},{day},{alive},{},{},{},{},{},",
                        b.meals,
                        w.output[0] - base.output[0],
                        w.output[1] - base.output[1],
                        workers[0].len(),
                        workers[1].len()
                    );
                    if let Some(a) = &w.town {
                        let refused: u64 = a.minds.iter().map(|m| m.refused).sum();
                        let shifts: u64 = a.minds.iter().map(|m| m.shifts).sum();
                        let f = a.properties[1].company.as_ref();
                        let book = f.map_or_else(Default::default, |f| f.statement(7));
                        let names = f
                            .map(|f| {
                                f.staff
                                    .iter()
                                    .map(|&i| w.people[i].name.clone())
                                    .collect::<Vec<_>>()
                                    .join(" / ")
                            })
                            .unwrap_or_default();
                        let manager = f.map_or("", |f| w.people[f.manager].name.as_str());
                        println!(
                            "{},{refused},{shifts},{},{},{},{manager},{names},{},{},{},{},{},{},{},{external}",
                            a.hired,
                            a.ended,
                            a.conversions,
                            a.visual(w.clock.now, 1),
                            f.map_or(0, |f| f.cash),
                            book.sales,
                            book.materials,
                            book.wages,
                            book.overhead,
                            book.rent,
                            book.profit()
                        );
                    } else {
                        println!(",,,,,workshop,,,,,,,,,,");
                    }
                }
            }
        }
    }
}
