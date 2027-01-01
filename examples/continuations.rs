//! Replay each historical decision from the same prefix, allowing all earlier changes.
use village::*;
fn main() {
    println!(
        "seed,id,minute,mentor,trade,actual_coins,held_coins,held_trade,actual_health,held_health"
    );
    for seed in [53, 9, 7, 44, 0, 1, 2, 3, 4, 5] {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.boundary = Some(Box::default());
        w.productive();
        let start = w.clock.now;
        let end = start + 30 * DAY;
        let mut actual = w.clone();
        actual.advance(30 * DAY);
        for row in include_str!("../research/employment/changes.csv")
            .lines()
            .skip(1)
        {
            let r: Vec<_> = row.split(',').collect();
            if r[0] != seed.to_string() {
                continue;
            }
            let i: usize = r[1].parse().unwrap();
            let t = start + r[4].parse::<u64>().unwrap();
            while !w
                .clock
                .entries
                .first()
                .is_some_and(|e| e.0 == t && e.2 == i)
            {
                assert!(w.clock.entries.first().unwrap().0 <= t);
                w.step();
            }
            let mut held = w.clone();
            held.production.as_mut().unwrap().workers[i].next_change = end + 1;
            w.step();
            assert_eq!(JOBS[w.people[i].job], r[3]);
            held.advance(end - held.clock.now);
            let a = &actual.people[i];
            let b = &held.people[i];
            println!(
                "{seed},{i},{},{},{},{},{},{},{},{}",
                r[4], r[11], r[3], a.coins, b.coins, JOBS[b.job], a.health, b.health
            );
        }
    }
}
