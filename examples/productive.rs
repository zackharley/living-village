use village::*;
fn main() {
    let trace = std::env::args().any(|s| s == "--trace");
    if trace {
        eprintln!("case,minute,action,other");
    }
    println!(
        "seed,case,day,boards,bread,iron,wood,wood_left,trees_cut,wood_denials,planes,shared,repairs,extra_shifts,apprentices,pots,matilda_coins,matilda_invested,matilda_boards_shifts,matilda_trade,gaps,dead,treasury,empty_hours,wood_used,starvation_hits"
    );
    for seed in [53, 9, 7, 44, 0, 1, 2, 3, 4, 5] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        for case in [
            "control",
            "productive",
            "fixed_jobs",
            "no_investment",
            "poor_woods",
            "reserve",
            "priority",
            "pottery",
            "gift",
            "loss",
        ] {
            if (case == "gift" && seed != 53) || (case == "loss" && seed != 9) {
                continue;
            }
            let mut w = base.clone();
            if case == "loss" {
                let smiths: Vec<_> = (1..50).filter(|&i| w.people[i].job == 2).collect();
                assert_eq!(smiths.len(), 1);
                w.damage(None, smiths[0], 100);
            }
            if case == "gift" {
                assert!(w.people[0].coins >= 5);
                w.people[0].coins -= 5;
                w.people[8].coins += 5;
            }
            w.boundary = Some(Box::default());
            if case != "control" {
                w.productive();
                let c = w.production.as_mut().unwrap();
                c.switching = case != "fixed_jobs";
                c.investment = case != "no_investment";
                if matches!(case, "poor_woods" | "reserve" | "priority") {
                    c.resources.get_mut("woodland").unwrap().daily = 5;
                    if case == "priority" {
                        c.recipes
                            .get_mut("boards")
                            .unwrap()
                            .reserve
                            .insert("wood".into(), 10);
                    }
                    if case == "reserve" {
                        c.recipes
                            .get_mut("boards")
                            .unwrap()
                            .materials
                            .remove("wood");
                    }
                }
                if case == "pottery" {
                    c.side = serde_json::from_str(include_str!("../data/pottery.json")).unwrap();
                    c.resources.insert(
                        "clay".into(),
                        Resource {
                            available: 40,
                            capacity: 40,
                            daily: 8,
                            taken: 0,
                            renewed: 0,
                        },
                    );
                }
            }
            let (cash, goods) = w.accounts();
            let mut gaps = 0;
            let mut hits = 0;
            let mut empty = 0;
            for hour in 1..=720 {
                let end_time = w.clock.now + 60;
                while w.clock.entries.first().is_some_and(|e| e.0 <= end_time) {
                    let serial = w.serial;
                    w.step();
                    let emitted = (w.serial - serial) as usize;
                    assert!(emitted <= w.events.len());
                    for e in w.events.iter().skip(w.events.len() - emitted) {
                        hits += usize::from(e.kind == "starvation damage");
                        if trace
                            && seed == 53
                            && matches!(case, "productive" | "gift")
                            && e.actor == 8
                            && matches!(
                                e.kind.as_str(),
                                "accepted local apprenticeship"
                                    | "commissioned plane"
                                    | "commissioned shared plane"
                                    | "repaired plane"
                                    | "training complete"
                            )
                        {
                            eprintln!(
                                "{case},{},{},{}",
                                e.at - base.clock.now,
                                e.kind,
                                e.target
                                    .filter(|&id| id != 8)
                                    .map(|id| w.people[id].name.clone())
                                    .unwrap_or_default()
                            );
                        }
                    }
                }
                w.clock.now = end_time;
                let (money, end) = w.accounts();
                let s = w.society.as_ref().unwrap();
                let b = w.boundary.as_ref().unwrap();
                assert_eq!(
                    money,
                    cash + b.receipts.iter().sum::<i64>() - s.imports / 2 * 3
                );
                let c = w.production.as_deref();
                for g in 0..12 {
                    let mut used = b.ingredients[g] + c.map_or(0, |c| c.consumed[g]);
                    if g == 0 {
                        used += b.meals - s.imports;
                    }
                    if g == 9 {
                        used += b.tools_used;
                    }
                    assert_eq!(
                        end[g],
                        goods[g] + (w.output[g] - base.output[g]) as i64 - used - b.exports[g],
                        "{seed} {case} {hour} {g}"
                    );
                }
                empty += usize::from(w.stock[0] == 0);
                gaps += w.people[1..]
                    .iter()
                    .filter(|p| {
                        p.health > 0
                            && p.hunger >= 110
                            && p.inventory[0] == 0
                            && w.stock[0] > 0
                            && p.coins < w.price(0)
                    })
                    .count();
                if [24, 168, 720].contains(&hour) {
                    w.check();
                    let made = |g: usize| w.output[g] - base.output[g];
                    let stats = if let Some(c) = c {
                        let f = &c.resources["woodland"];
                        assert_eq!(f.taken + f.available as u64, 40 + f.renewed);
                        format!(
                            "{},{},{},{},{},{},{},{},{}",
                            f.taken,
                            c.blocked[1],
                            c.planes.len(),
                            c.pooled,
                            c.repairs,
                            c.plane_shifts,
                            c.workers.iter().map(|a| a.retrained).sum::<u32>(),
                            c.crafts.get("pots").copied().unwrap_or(0),
                            if seed == 53 {
                                format!(
                                    "{},{},{},{}",
                                    w.people[8].coins,
                                    c.workers[8].invested,
                                    c.workers[8].practice[1] - 12,
                                    JOBS[w.people[8].job]
                                )
                            } else {
                                ",,,".into()
                            }
                        )
                    } else {
                        format!(
                            ",,,,,,,,{},,,",
                            if seed == 53 {
                                w.people[8].coins.to_string()
                            } else {
                                String::new()
                            }
                        )
                    };
                    println!(
                        "{seed},{case},{},{},{},{},{},{},{stats},{gaps},{},{},{empty},{},{hits}",
                        hour / 24,
                        made(1),
                        made(0),
                        made(2),
                        made(7),
                        w.stock[7],
                        w.people[1..].iter().filter(|p| p.health == 0).count(),
                        w.treasury,
                        c.map_or(0, |c| c.consumed[7])
                    );
                }
            }
        }
    }
}
