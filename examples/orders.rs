//! M86: cumulative replay of the same openings, one rule at a time.
use village::*;
fn main() {
    println!(
        "seed,supply,stage,day,alive,meals,baked,empty_hours,attempts,blocked,wasted,wood,boards,posted_trips,signed,novices,refusals,raises,fees,help,cautious,outbid,capital,sales,inputs,payroll,till"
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
        for supply in [20, 10, 5, 0, 21, 22] {
            for stage in 79..=85 {
                if supply == 0 && stage != 85 && stage != 79 {
                    continue;
                }
                if supply == 22 && stage < 84 {
                    continue;
                }
                let mut w = base.clone();
                if supply == 22 {
                    for i in 1..w.people.len() {
                        if let House::Dependent(j) | House::Kin(j) =
                            w.society.as_ref().unwrap().families[i]
                        {
                            w.people[j].coins += w.people[i].coins;
                            w.people[i].coins = 0;
                        }
                    }
                }
                let c = w.production.as_mut().unwrap();
                c.resources.get_mut("woodland").unwrap().daily = supply.min(20);
                if supply == 21 {
                    for p in &mut w.people[1..] {
                        if p.job == 0 {
                            p.job = 5;
                        }
                    }
                }
                if supply == 0 {
                    for name in ["woodland", "fields"] {
                        let r = c.resources.get_mut(name).unwrap();
                        r.daily = 0;
                        r.available = 0;
                    }
                    for g in [7, 3, 4] {
                        w.stock[g] = 0;
                    }
                    let s = w.society.as_mut().unwrap();
                    s.wood_waiting = 0;
                    s.flour_waiting = 0;
                }
                let scenario = if supply == 22 {
                    "pooled".to_string()
                } else if supply == 21 {
                    "no_bakers".to_owned()
                } else {
                    supply.to_string()
                };
                w.enable_skills(Mode::Combined);
                if stage >= 80 {
                    w.open_bakery();
                    let b = w.bakery_mut();
                    b.notices = stage >= 81;
                    b.bargain = stage >= 82;
                    b.prices = stage >= 83;
                    b.lessons = stage >= 84;
                    b.households = stage >= 85;
                }
                let (money, goods) = w.accounts();
                let mut empty = 0;

                for hour in 1..=60 * 24 {
                    w.advance(60);
                    if w.stock[0] == 0 {
                        empty += 1;
                    }
                    if hour % 24 != 0 {
                        continue;
                    }
                    w.check();
                    let (cash, end) = w.accounts();
                    let b = w.boundary.as_ref().unwrap();
                    let s = w.society.as_ref().unwrap();
                    let c = w.production.as_ref().unwrap();
                    assert_eq!(
                        cash,
                        money + b.receipts.iter().sum::<i64>() - s.imports / 2 * 3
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
                            goods[g] + (w.output[g] - base.output[g]) as i64 - used - b.exports[g]
                        );
                    }
                    if supply == 0 {
                        assert_eq!(w.output[0], base.output[0]);
                    }
                    if let Some(a) = w.bakery() {
                        a.check();
                    }
                    if hour % 720 != 0 {
                        continue;
                    }
                    let a = w.skills().unwrap();
                    let other = Bakery::default();
                    let f = w.bakery().unwrap_or(&other);
                    let values = [
                        hour / 24,
                        w.people[1..].iter().filter(|p| p.health > 0).count() as u64,
                        b.meals as u64,
                        w.output[0] - base.output[0],
                        empty,
                        a.attempts.iter().sum(),
                        a.blocked,
                        a.failed[0],
                        w.output[7] - base.output[7],
                        w.output[1] - base.output[1],
                        f.dispatches,
                        f.signed,
                        f.beginner,
                        f.refused,
                        f.raises,
                        f.fees as u64,
                        f.support as u64,
                        f.cautious,
                        f.outbid,
                        f.capital as u64,
                        f.sales as u64,
                        f.inputs as u64,
                        f.payroll as u64,
                        f.till as u64,
                    ];
                    println!(
                        "{seed},{scenario},{stage},{}",
                        values.map(|n| n.to_string()).join(",")
                    );
                }
            }
        }
    }
}
