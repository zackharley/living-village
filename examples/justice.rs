use village::*;
fn main() {
    let trace = std::env::args().nth(1).map(|x| x.parse::<u64>().unwrap());
    let kinds = [
        "bread theft",
        "failed theft",
        "threat",
        "attack",
        "killing",
        "household warning",
        "avoided conversation",
        "withheld bread",
        "dismissal",
        "complaint",
        "corroborated",
    ];
    if trace.is_none() {
        println!(
            "seed,justice,thefts,failed,threats,attacks,kills,warnings,avoided,withheld,dismissals,filings,corroborated,unfed"
        );
    }
    for seed in 0..100 {
        if trace.is_some_and(|x| x != seed) {
            continue;
        }
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.shortage("public");
        for on in [false, true] {
            let mut w = base.clone();
            if on {
                w.enable_justice();
            }
            let mut counts = [0; 11];
            let mut ate = [false; 50];
            let start = w.clock.now;
            while let Some(&(_, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + 3 * DAY)
            {
                let old = w.serial;
                let h = w.people[i].hunger;
                w.step();
                ate[i] |= w.people[i].activity == "eat" || w.people[i].hunger < h;
                assert!(w.serial - old <= w.events.len() as u64);
                for e in w
                    .events
                    .iter()
                    .rev()
                    .take((w.serial - old) as usize)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    if let Some(j) = kinds.iter().position(|&k| k == e.kind) {
                        counts[j] += 1;
                        if trace.is_some() && on {
                            println!(
                                "{} {:02}:{:02} #{} {} | {} | {} | {} | {:?}",
                                1 + (e.at - start + 600) / DAY,
                                e.at % DAY / 60,
                                e.at % 60,
                                e.id,
                                w.places[e.site],
                                w.people[e.actor].name,
                                e.kind,
                                w.people[e.target.unwrap()].name,
                                e.parents
                            );
                        }
                    }
                }
            }
            if trace.is_none() {
                println!(
                    "{seed},{on},{},{}",
                    counts.map(|x| x.to_string()).join(","),
                    ate[1..].iter().filter(|&&v| !v).count()
                );
            }
        }
    }
}
