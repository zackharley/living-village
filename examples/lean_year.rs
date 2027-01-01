//! Trace the outlier separately so the original 90-day cohort stays intact.
use village::*;
fn main() {
    let mut w = World::archived_opening(53, true);
    w.advance(0);
    w.begin_survival("ordinary");
    w.enable_justice();
    w.settle("village");
    let start = w.clock.now;
    println!("day,minute,person,job,activity,health,coins,market,price,carried,kind");
    while let Some(&(t, _, _)) = w.clock.entries.first().filter(|e| e.0 <= start + 365 * DAY) {
        let serial = w.serial;
        w.step();
        for e in w.events.iter().rev().take((w.serial - serial) as usize) {
            if matches!(
                e.kind.as_str(),
                "starvation damage" | "natural death" | "killing"
            ) {
                let p = &w.people[e.target.unwrap_or(e.actor)];
                println!(
                    "{},{},{},{},{},{},{},{},{},{},{}",
                    1 + (t - start) / DAY,
                    t - start,
                    p.name,
                    JOBS[p.job],
                    p.activity,
                    p.health,
                    p.coins,
                    w.stock[0],
                    w.price(0),
                    p.inventory[0],
                    e.kind
                );
            }
        }
    }
    w.check();
}
