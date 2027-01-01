//! Paired trials. Stream events before the bounded log rolls over.
use village::*;
fn main() {
    println!(
        "seed,rules,case,leave,removed,cleaned,buried,boards,heir,worker,warnings,requests,followups,matilda_health,matilda_shifts,matilda_market,matilda_damage,matilda_relief,deaths"
    );
    let n = std::env::args().nth(1).map_or(10, |s| s.parse().unwrap());
    for seed in [44, 53]
        .into_iter()
        .chain((0..n).filter(|i| *i != 44 && *i != 53))
    {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        for case in ["blood", "unmarked", "ordinary"] {
            if case == "ordinary" && seed != 53 && seed != 44 && n < 50 {
                continue;
            }
            for modern in [false, true] {
                let mut w = base.clone();
                let start = w.clock.now;
                let scene = case != "ordinary";
                if modern {
                    w.inhabit_m60(if scene { "aftermath" } else { "village" });
                }
                if seed == 44 && case == "blood" && modern {
                    for (j, p) in w
                        .people
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter(|(_, p)| p.home == w.people[1].home)
                    {
                        eprintln!(
                            "0,{},{} age {},{:?}",
                            p.name,
                            JOBS[p.job],
                            p.age,
                            w.society.as_ref().unwrap().families[j]
                        );
                    }
                }
                if scene {
                    assert!(w.damage_with_evidence(Some(0), 1, 100, case == "blood"));
                    w.advance(0);
                }
                w.begin_survival("ordinary");
                w.enable_justice();
                if !modern {
                    w.settle(if scene { "aftermath" } else { "village" });
                }
                let mut marks = [0; 5];
                let mut counts = [0; 7];
                let mut worker = String::new();
                let days = if scene { 7 } else { 90 };
                while let Some(&(t, _, i)) = w
                    .clock
                    .entries
                    .first()
                    .filter(|e| e.0 <= start + days * DAY)
                {
                    let coins = w.people[8].coins;
                    let serial = w.serial;
                    let b = w.output[1];
                    w.step();
                    if i == 8
                        && w.people[i].activity == "market labour"
                        && w.people[i].coins > coins
                    {
                        counts[4] += 1;
                    }
                    if scene && marks[0] == 0 && w.people[2].destination.is_some() {
                        marks[0] = t - start
                    }
                    if w.output[1] > b {
                        if marks[4] == 0 {
                            marks[4] = t - start;
                            worker = w.people[i].name.clone();
                        }
                        if i == 8 {
                            counts[3] += 1;
                        }
                    }
                    for e in w
                        .events
                        .iter()
                        .rev()
                        .take((w.serial - serial) as usize)
                        .rev()
                    {
                        match e.kind.as_str() {
                            "starvation damage" if e.actor == 8 => counts[5] += 1,
                            "relief loaf" if e.actor == 8 => counts[6] += 1,
                            "removed body" if e.target == Some(1) => marks[1] = t - start,
                            "finished cleaning" if e.site == 1 && marks[2] == 0 => {
                                marks[2] = t - start
                            }
                            "burial" if e.target == Some(1) => {
                                marks[3] = t - start;
                                if !modern {
                                    marks[1] = t - start;
                                }
                            }
                            "warned a neighbour" => counts[0] += 1,
                            "request declined" => counts[1] += 1,
                            "answered an earlier request" => counts[2] += 1,
                            _ => (),
                        }
                        if seed == 44
                            && case == "blood"
                            && modern
                            && matches!(
                                e.kind.as_str(),
                                "undertook to collect body"
                                    | "warned a neighbour"
                                    | "burial"
                                    | "removed body"
                                    | "finished cleaning"
                                    | "delivered to chapel"
                                    | "left after seeing someone trusted"
                                    | "could not find body"
                            )
                        {
                            eprintln!(
                                "{},{},{},{}",
                                t - start,
                                w.people[e.actor].name,
                                e.kind,
                                e.target.map_or(String::new(), |j| w.people[j].name.clone())
                            );
                        }
                    }
                }
                w.check();
                let heir = w
                    .bodies
                    .iter()
                    .find(|b| b.victim == 1)
                    .and_then(|b| b.heir)
                    .map_or(String::new(), |h| w.people[h].name.clone());
                let deaths = w.people.iter().skip(1).filter(|p| p.health == 0).count();
                println!(
                    "{seed},{},{case},{},{},{},{},{},{heir},{worker},{},{},{},{},{},{},{}",
                    if modern { "M60" } else { "M50" },
                    marks[0],
                    marks[1],
                    marks[2],
                    marks[3],
                    marks[4],
                    counts[0],
                    counts[1],
                    counts[2],
                    if seed == 53 {
                        w.people[8].health.to_string()
                    } else {
                        String::new()
                    },
                    if seed == 53 {
                        counts[3].to_string()
                    } else {
                        String::new()
                    },
                    if seed == 53 {
                        format!("{},{},{}", counts[4], counts[5], counts[6])
                    } else {
                        ",,".into()
                    },
                    deaths
                );
            }
        }
    }
}
