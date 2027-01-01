//! One opening per seed. Stream events before eviction. M60 is re-run for comparison.
use village::*;
fn main() {
    let trace_only = std::env::args().any(|a| a == "--encounters");
    let n = std::env::args()
        .nth(1)
        .map_or(100, |s| s.parse::<u64>().unwrap());
    println!("seed,rules,case,asks,refusals,accepted,removed,delivered,lay,buried,boards,deaths");
    eprintln!("seed,case,minute,actor,action,target,site,id,parent,reason");
    for seed in [34, 68, 25, 75, 44, 53]
        .into_iter()
        .chain((0..n).filter(|s| ![34, 68, 25, 75, 44, 53].contains(s)))
    {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        for case in ["blood", "unmarked", "ordinary"] {
            for modern in [true, false] {
                let scene = case != "ordinary";
                if trace_only && (!modern || !scene) {
                    continue;
                }
                let mut w = base.clone();
                let start = w.clock.now;
                let kind = if scene { "aftermath" } else { "village" };
                if modern {
                    w.inhabit(kind)
                } else {
                    w.inhabit_m60(kind)
                }
                if scene {
                    assert!(w.damage_with_evidence(Some(0), 1, 100, case == "blood"));
                    w.advance(0);
                }
                w.begin_survival("ordinary");
                w.enable_justice();
                let mut marks = [0; 8];
                let end = start + if scene { 7 } else { 90 } * DAY;
                while let Some(&(t, _, _)) = w.clock.entries.first().filter(|e| e.0 <= end) {
                    let serial = w.serial;
                    let b = w.output[1];
                    w.step();
                    if b < w.output[1] && marks[7] == 0 {
                        marks[7] = t - start;
                    }
                    for e in w
                        .events
                        .iter()
                        .rev()
                        .take((w.serial - serial) as usize)
                        .rev()
                    {
                        let v = e.target == Some(1);
                        match e.kind.as_str() {
                            "asked for help collecting a body" => marks[0] += 1,
                            "declined collection" => marks[1] += 1,
                            "accepted collection" => marks[2] += 1,
                            "removed body" if v => marks[3] = t - start,
                            "delivered to chapel" if v => marks[4] = t - start,
                            "began lay burial" if v => marks[5] = t - start,
                            "burial" if v => {
                                assert_eq!(marks[6], 0);
                                assert!(marks[4] > 0);
                                marks[6] = t - start;
                            }
                            "confirmed help still needed"
                            | "went to check the scene"
                            | "found no body to collect"
                            | "confirmed existing duty"
                            | "returning to check chapel"
                            | "could not find body"
                            | "confirmed burial"
                            | "began priestly burial"
                            | "undertook to collect body" => (),
                            _ => continue,
                        }
                        if modern && (trace_only || [25, 34, 44, 68, 75].contains(&seed)) && scene {
                            eprintln!(
                                "{seed},{case},{},{},{},{},{},{},{},{}",
                                t - start,
                                w.people[e.actor].name,
                                e.kind,
                                e.target.map_or(String::new(), |j| w.people[j].name.clone()),
                                w.places[e.site],
                                e.id,
                                e.parents.first().copied().unwrap_or(0),
                                e.blocked.as_deref().unwrap_or("")
                            );
                        }
                    }
                }
                w.check();
                assert_eq!(marks[0], marks[1] + marks[2]);
                println!(
                    "{seed},{},{case},{},{}",
                    if modern { "M61" } else { "M60" },
                    marks.map(|m| m.to_string()).join(","),
                    w.people.iter().skip(1).filter(|p| p.health == 0).count()
                );
            }
        }
    }
}
