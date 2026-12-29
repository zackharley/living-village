use village::*;
fn main() {
    println!(
        "seed,id,from,to,elapsed_min,delays,span_min,practice,primary_shifts,reason,coins,mentor"
    );
    for seed in [53, 9, 7, 44, 0, 1, 2, 3, 4, 5] {
        let mut base = World::playable(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        base.boundary = Some(Box::default());
        base.productive();
        let start = base.clock.now;
        for poor in [false, true] {
            for wait in [false, true] {
                let mut w = base.clone();
                let mut switches = 0;
                let mut foresters = 0;
                let mut first = [0; 50];
                let mut reason = [""; 50];
                let mut shifts = [0; 50];
                let mut last = [0; 50];
                if poor {
                    w.production
                        .as_mut()
                        .unwrap()
                        .resources
                        .get_mut("woodland")
                        .unwrap()
                        .daily = 5;
                }
                for day in 1..=if poor { 90 } else { 30 } {
                    while let Some(&(t, _, i)) =
                        w.clock.entries.first().filter(|e| e.0 <= start + day * DAY)
                    {
                        let c = w.production.as_ref().unwrap();
                        let a = &c.workers[i];
                        let j = w.people[i].job;
                        let (coin, delays, miss, exp, ret, bad, ser) = (
                            w.people[i].coins,
                            a.delays,
                            a.missed,
                            a.practice[j],
                            a.retrained,
                            c.blocked[j],
                            w.serial,
                        );
                        let old = w.production.as_ref().unwrap().switching;
                        if wait && j == 7 && delays > 0 && t < first[i] + DAY {
                            w.production.as_mut().unwrap().switching = false;
                        }
                        w.step();
                        w.production.as_mut().unwrap().switching = old;
                        let c = w.production.as_ref().unwrap();
                        let a = &c.workers[i];
                        if a.missed > miss {
                            if delays == 0 {
                                first[i] = t;
                                reason[i] = "";
                            }
                            let r = if c.blocked[j] > bad {
                                "inputs"
                            } else {
                                "plane"
                            };
                            if reason[i] == "" {
                                reason[i] = r;
                            } else if reason[i] != r {
                                reason[i] = "mixed";
                            }
                            last[i] = t;
                        }
                        if a.practice[j] > exp {
                            shifts[i] += 1;
                        }
                        if a.retrained > ret {
                            switches += 1;
                            foresters += usize::from(j == 7);
                        }
                        if a.retrained > ret && !poor && !wait {
                            let e = w
                                .events
                                .iter()
                                .rev()
                                .find(|e| e.id > ser && e.kind == "accepted local apprenticeship")
                                .unwrap();
                            println!(
                                "{seed},{i},{},{},{},{delays},{},{exp},{},{},{coin},{}",
                                JOBS[j],
                                JOBS[w.people[i].job],
                                t - start,
                                last[i] - first[i],
                                shifts[i],
                                reason[i],
                                e.target.unwrap()
                            );
                            shifts[i] = 0;
                        }
                    }
                    if day % 30 == 0 {
                        w.check();
                        eprintln!(
                            "{day},{seed},{poor},{wait},{switches},{foresters},{},{},{},{},{}",
                            w.output[0] - base.output[0],
                            w.output[7] - base.output[7],
                            w.people[1..].iter().filter(|p| p.health == 0).count(),
                            JOBS[w.people[8].job],
                            w.people[8].coins
                        );
                    }
                    if poor && !wait && seed == 2 {
                        let d = w.people[1..].iter().filter(|p| p.health == 0).count();
                        if (21..=30).contains(&day) {
                            let jobs = |j| {
                                w.people[1..]
                                    .iter()
                                    .filter(|p| p.job == j && p.health > 0)
                                    .count()
                            };
                            eprintln!(
                                "{seed} {day} {d} {} {} {} {} {} {} {} {} {}",
                                w.stock[0],
                                w.stock[7],
                                w.output[0] - base.output[0],
                                w.output[1] - base.output[1],
                                w.output[7] - base.output[7],
                                jobs(0),
                                jobs(1),
                                jobs(7),
                                w.society.as_ref().unwrap().wood_waiting
                            );
                        }
                    }
                }
            }
        }
    }
}
