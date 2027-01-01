//! Inspect food encounters in one village in calendar order.
use village::*;
fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args.next().unwrap_or_else(|| "7".into()).parse().unwrap();
    let mode = args.next().unwrap_or_else(|| "public".into());
    let mut w = World::archived_opening(seed, true);
    w.advance(0);
    w.shortage(&mode);
    let start = w.clock.now;
    while w
        .clock
        .entries
        .first()
        .is_some_and(|e| e.0 <= start + 3 * DAY)
    {
        let old = w.serial;
        w.step();
        for e in w
            .events
            .iter()
            .rev()
            .take((w.serial - old) as usize)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            if matches!(
                e.kind.as_str(),
                "bread theft"
                    | "failed theft"
                    | "threat"
                    | "resistance"
                    | "attack"
                    | "killing"
                    | "extorted bread"
                    | "shared bread"
                    | "request declined"
            ) {
                let j = e.target.unwrap();
                println!(
                    "{} {:02}:{:02} | {} | {} | {} | {}",
                    (e.at - start + 600) / DAY + 1,
                    e.at % DAY / 60,
                    e.at % 60,
                    w.places[e.site],
                    w.people[e.actor].name,
                    e.kind,
                    w.people[j].name
                );
            }
        }
    }
}
