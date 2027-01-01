use village::*;
const CASES: [&str; 9] = [
    "ordinary", "ration", "private", "quiet", "public", "few", "false", "hidden", "none",
];
fn main() {
    println!(
        "seed,case,meals,unfed,requests,gifts,stolen,failed,demands,yielded,resisted,attacks,killed,damage,dead,rumours,lies,accused,william,day7dead"
    );
    for seed in 0..100 {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        for mode in CASES {
            let mut w = base.clone();
            w.shortage(mode);
            let start = w.clock.now;
            let mut meals = [0; 50];
            let counts = |w: &World| {
                w.intents
                    .values()
                    .fold((0, 0), |(a, b), m| (a + m.requests, b + m.help))
            };
            let (a, b) = counts(&w);
            let kinds = [
                "bread theft",
                "failed theft",
                "threat",
                "extorted bread",
                "resistance",
                "attack",
                "killing",
                "starvation damage",
                "word of bread",
                "misdirection",
            ];
            let mut events = [0; 10];
            let mut accused = 0;
            while let Some(&(_, _, i)) = w.clock.entries.first().filter(|e| e.0 <= start + 3 * DAY)
            {
                let old = w.serial;
                let h = w.people[i].hunger;
                w.step();
                if i > 0 && (w.people[i].activity == "eat" || w.people[i].hunger < h) {
                    meals[i] += 1;
                }
                assert!(w.serial - old <= w.events.len() as u64);
                for e in w.events.iter().rev().take((w.serial - old) as usize) {
                    if let Some(j) = kinds.iter().position(|&k| k == e.kind) {
                        events[j] += 1;
                        if j <= 2 && e.target == Some(1 + ((seed + 10) % 49) as usize) {
                            accused += 1
                        }
                    }
                }
            }
            let (asks, gifts) = counts(&w);
            let dead = |w: &World| w.people[1..].iter().filter(|p| p.health == 0).count();
            let total: i32 = meals.iter().sum();
            if matches!(mode, "quiet" | "public" | "few" | "false" | "hidden") {
                assert_eq!(
                    total + w.people.iter().map(|p| p.inventory[0] as i32).sum::<i32>(),
                    60
                );
            }
            if mode == "none" {
                assert_eq!(total, 0);
            }
            let d = dead(&w);
            while w
                .clock
                .entries
                .first()
                .is_some_and(|e| e.0 <= start + 7 * DAY)
            {
                w.step();
            }
            println!(
                "{seed},{mode},{total},{},{},{},{},{},{},{},{},{},{},{},{d},{},{},{accused},{},{}",
                meals[1..].iter().filter(|&&n| n == 0).count(),
                asks - a,
                gifts - b,
                events[0],
                events[1],
                events[2],
                events[3],
                events[4],
                events[5],
                events[6],
                events[7],
                events[8],
                events[9],
                meals[2],
                dead(&w)
            );
        }
    }
}
