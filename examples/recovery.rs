//! Same openings as M71. Rows describe one village, not pooled individuals.
use village::*;
fn main() {
    println!(
        "seed,supply,mode,day,alive,meals,baked,empty_hours,first_refill_hours,occupations,household_cash,attempts,failures,partial,guided,graduates,experienced_side_shifts,blocked,wasted_fuel,wood,bakers,foresters,side_pay"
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
        for supply in [20, 10, 5, 0, 21] {
            for (label, mode) in [
                ("baseline", None),
                ("return", Some(Mode::Return)),
                ("open", Some(Mode::Open)),
                ("practice", Some(Mode::Practice)),
                ("teaching", Some(Mode::Teaching)),
                ("combined", Some(Mode::Combined)),
                ("claim", Some(Mode::Combined)),
                ("forget", Some(Mode::Combined)),
            ] {
                if supply != 5 && matches!(label, "claim" | "forget") {
                    continue;
                }
                let mut w = base.clone();
                // The no-bakers replay changes the occupation but retains skill.
                if supply == 21 {
                    for p in &mut w.people[1..] {
                        if p.job == 0 {
                            p.job = 5;
                        }
                    }
                }
                let scenario = if supply == 21 {
                    "no_bakers".to_owned()
                } else {
                    supply.to_string()
                };
                let c = w.production.as_mut().unwrap();
                c.resources.get_mut("woodland").unwrap().daily = supply.min(20);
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
                if let Some(m) = mode {
                    w.enable_skills(m);
                    let s = w.production.as_mut().unwrap().skills.as_mut().unwrap();
                    if label == "claim" {
                        s.claim_minutes = 90;
                    }
                    if label == "forget" {
                        s.remember_blocks = false;
                    }
                }
                let (money, goods) = w.accounts();
                let mut empty = 0;
                let mut first = None;
                let mut recovery = None;
                for hour in 1..=60 * 24 {
                    w.advance(60);
                    if w.stock[0] == 0 {
                        empty += 1;
                        first.get_or_insert(hour);
                    } else if let Some(at) = first {
                        recovery.get_or_insert(hour - at);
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
                    if hour % 720 != 0 {
                        continue;
                    }
                    let mut jobs = [0; 12];
                    for p in &w.people[1..] {
                        if p.health > 0 {
                            jobs[p.job] += 1;
                        }
                    }
                    let mut houses = std::collections::BTreeMap::new();
                    for (i, p) in w.people.iter().enumerate().skip(1) {
                        let head = match s.families[i] {
                            House::Kin(h) | House::Dependent(h) => h,
                            _ => i,
                        };
                        *houses.entry(head).or_insert(0) += p.coins;
                    }
                    let mut balances = houses.into_values().collect::<Vec<_>>();
                    balances.sort();
                    let mut stats = [0u64; 8];
                    let mut pay = 0;
                    if let Some(a) = w.skills() {
                        stats = [
                            a.attempts.iter().sum(),
                            a.failed.iter().sum(),
                            a.partial.iter().sum(),
                            a.taught,
                            a.graduated,
                            a.returns,
                            a.blocked,
                            a.failed[0],
                        ];
                        pay = a.students.iter().map(|x| x.earnings).sum::<i64>();
                    }
                    println!(
                        "{seed},{scenario},{label},{},{},{},{},{empty},{},{},{},{},{},{},{},{}",
                        hour / 24,
                        jobs.iter().sum::<i32>(),
                        b.meals,
                        w.output[0] - base.output[0],
                        recovery.map_or(String::new(), |r| r.to_string()),
                        jobs.iter().filter(|&&n| n > 0).count(),
                        balances[balances.len() / 2],
                        stats.map(|n| n.to_string()).join(","),
                        w.output[7] - base.output[7],
                        jobs[0],
                        jobs[7],
                        pay
                    );
                }
            }
        }
    }
}
