//! Diagnostic only. Can earnings reach a relative without simultaneous visits?
use village::*;
fn run(seed: u64, bid: u32, shared: bool) {
    let mut w = World::with_finances(seed, bid, Funding::Individual);
    let households: Vec<_> = w
        .society
        .as_ref()
        .unwrap()
        .families
        .iter()
        .enumerate()
        .map(|(i, h)| match *h {
            House::Kin(j) | House::Dependent(j) => Some(j),
            House::Head => Some(i),
            House::Lodger => None,
        })
        .collect();
    if seed == 53 {
        assert_eq!(w.people[2].name, "William");
        assert_eq!(w.people[32].name, "Edith 32");
        assert_eq!(households[2], Some(32));
        assert_eq!(w.people[2].home, w.people[32].home);
    }
    let mut purse = vec![0i64; w.people.len()];
    let mut deposits = 0;
    let mut draws = 0;
    let mut together = 0;
    let mut at_home = 0;
    let mut awake = 0;
    let mut market = 0;
    let mut william = 0;
    let mut edith = 0;
    let mut death = 0;
    for d in [7, 14, 30, 180] {
        let end = d * DAY + 600;
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= end) {
            let p = &w.people[i];
            let alive = p.health > 0;
            let a = &w.people[2];
            if seed == 53
                && i == 32
                && alive
                && p.coins == 0
                && p.inventory[0] == 0
                && p.hunger >= 80
                && a.coins >= 3
                && w.local(i, 2)
            {
                together += 1;
                at_home += usize::from(p.site == p.home);
                awake +=
                    usize::from(p.site == p.home && a.activity != "sleep" && p.activity != "sleep");
                market += usize::from(p.site == 0 && a.activity != "sleep");
            }
            // Between actions, only a resident physically at home can use the purse.
            if shared && i != 0 && alive && p.site == p.home && p.destination.is_none() {
                if let Some(head) = households[i] {
                    let old = p.coins + purse[head];
                    let give = (p.coins - 4).max(0);
                    let take = (2 - p.coins).max(0).min(purse[head]);
                    w.people[i].coins += take - give;
                    purse[head] += give - take;
                    assert_eq!(old, w.people[i].coins + purse[head]);
                    assert!(purse[head] >= 0);
                    deposits += give;
                    draws += take;
                    if i == 2 {
                        william += give;
                    }
                    if i == 32 {
                        edith += take;
                    }
                }
            }
            w.step();
            if i == 32 && alive && w.people[i].health == 0 {
                death = t;
            }
        }
        w.advance(end - w.clock.now);
        w.check();
        assert_eq!(deposits - draws, purse.iter().sum::<i64>());
        let alive = w.people.iter().skip(1).filter(|p| p.health > 0).count();
        let a = w.town.as_ref().unwrap();
        let p = &w.people[32];
        let q = &w.people[2];
        println!(
            "{seed},{bid},{shared},{d},{alive},{deposits},{draws},{},{},{},{},{},{},{},{},{william},{edith},{death},{together},{at_home},{market},{awake}",
            deposits - draws,
            a.support,
            p.health,
            p.coins,
            a.minds[32].wages,
            q.health,
            q.coins,
            a.minds[2].wages
        );
    }
}
fn main() {
    println!(
        "seed,bid,shared,day,alive,deposits,draws,balance,market_help,health32,coins32,wages32,health2,coins2,wages2,deposits2,draws32,death32,overlap53,home53,market53,awake_home53"
    );
    for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
        for bid in [1, 6] {
            for shared in [false, true] {
                run(seed, bid, shared)
            }
        }
    }
}
