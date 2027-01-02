//! Daily live roster audit across the M112 comparison villages.
use village::*;
fn main() {
    println!(
        "seed,board_price,elapsed_days,alive,flour_imports,wood_imports,bread_made,treasury,market_bread,starved,empty_market,short_cash,other_starvation"
    );
    for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
        for bid in [1, 6] {
            let mut w = World::with_finances(seed, bid, Funding::Individual);
            let mut losses = [0; 4];
            for day in 0..=180 {
                let end = day * DAY + 600;
                while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= end) {
                    let old = &w.people[i];
                    let alive = old.health > 0;
                    let empty = w.stock[0] == 0;
                    let short = old.coins < w.price(0);
                    let carrying = old.inventory[0] > 0;
                    let serial = w.serial;
                    w.step();
                    if alive
                        && i > 0
                        && w.people[i].health <= 0
                        && w.events
                            .iter()
                            .rev()
                            .take_while(|e| e.id > serial)
                            .any(|e| e.actor == i && e.kind == "starvation damage")
                    {
                        losses[0] += 1;
                        losses[if carrying {
                            3
                        } else if empty {
                            1
                        } else if short {
                            2
                        } else {
                            3
                        }] += 1;
                        if losses[0] == 1 {
                            eprintln!(
                                "{seed} {bid} first starvation at {t} {} market {} coins {}",
                                w.people[i].name, w.stock[0], w.people[i].coins
                            );
                        }
                    }
                }
                w.advance(end - w.clock.now);
                w.check();
                let town = w.town.as_ref().unwrap();
                for p in &town.properties {
                    if let Some(f) = &p.company {
                        let size = &town.catalog.sizes[p.size];
                        assert!(
                            f.staff.len() <= size.positions && f.max_attendance <= size.positions
                        );
                        let b = &town.catalog.businesses[f.kind];
                        for &i in &f.staff {
                            let c = town.minds[i].contract.expect("worker with no contract");
                            assert_eq!(
                                (c.site, c.generation, c.start, c.end, c.duration),
                                (p.site, p.generation, b.open * 60, b.close * 60, b.minutes)
                            );
                        }
                    }
                }
                assert!(w.output[2..].iter().all(|&x| x == 0));
                if matches!(day, 0 | 30 | 180) {
                    let imports = w.boundary.as_ref().unwrap().imports;
                    let alive = w.people.iter().skip(1).filter(|a| a.health > 0).count();
                    println!(
                        "{seed},{bid},{day},{alive},{},{},{},{},{},{},{},{},{}",
                        imports[4],
                        imports[7],
                        w.output[0],
                        w.treasury,
                        w.stock[0],
                        losses[0],
                        losses[1],
                        losses[2],
                        losses[3]
                    );
                }
            }
        }
    }
}
