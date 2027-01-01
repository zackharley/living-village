use village::*;
fn main() {
    println!("seed,arm,day,gaps,damage,deaths,carpenter_coins");
    for seed in [35, 41, 47, 53, 66, 69, 70, 77, 78, 92] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        for arm in ["normal", "within", "equal"] {
            let mut w = base.clone();
            if arm != "normal" {
                for group in 0..if arm == "within" { 12 } else { 1 } {
                    let ids: Vec<_> = (1..50)
                        .filter(|&i| arm == "equal" || w.people[i].job == group)
                        .collect();
                    let n = ids.len() as i64;
                    let total: i64 = ids.iter().map(|&i| w.people[i].coins).sum();
                    for (j, &i) in ids.iter().enumerate() {
                        w.people[i].coins =
                            total / n + i64::from((j as i64 + seed as i64) % n < total % n);
                    }
                    assert_eq!(total, ids.iter().map(|&i| w.people[i].coins).sum::<i64>());
                }
            }
            let (mut gaps, mut damage) = (0, 0);
            let start = w.clock.now;
            for hour in 1..=365 * 24 {
                while w
                    .clock
                    .entries
                    .first()
                    .is_some_and(|e| e.0 <= start + hour * 60)
                {
                    let ser = w.serial;
                    w.step();
                    damage += w
                        .events
                        .iter()
                        .rev()
                        .take((w.serial - ser) as usize)
                        .filter(|e| e.kind == "starvation damage")
                        .count();
                }
                let npc = &w.people[1..];
                gaps += npc
                    .iter()
                    .filter(|p| {
                        p.health > 0
                            && p.hunger >= 110
                            && p.inventory[0] == 0
                            && w.stock[0] > 0
                            && p.coins < w.price(0)
                    })
                    .count();
                if hour == 2160 || hour == 365 * 24 {
                    w.check();
                    println!(
                        "{seed},{arm},{},{gaps},{damage},{},{}",
                        hour / 24,
                        npc.iter().filter(|p| p.health == 0).count(),
                        npc.iter()
                            .filter(|p| p.job == 1)
                            .map(|p| p.coins)
                            .sum::<i64>()
                    );
                }
            }
        }
    }
}
