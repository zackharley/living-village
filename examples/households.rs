//! Paired 180-day replays. Timings go to stderr, deterministic evidence to stdout.
use std::collections::BTreeMap;
use village::{
    economy::{Asset, Entity, Reason},
    *,
};
fn run(seed: u64, bid: u32, policy: Funding) {
    let mut w = World::with_finances(seed, bid, policy);
    let mut starved = 0;
    let mut killed = 0;
    let mut funded = 0;
    let mut purchases = 0;
    let mut draws = 0;
    let mut edith = 0;
    let mut william = 0;
    let mut packed = 0;
    let mut workers = std::collections::BTreeSet::new();
    let mut last = w.ledger.sequence();
    for day in [7, 14, 30, 180] {
        let end = day * DAY + 600;
        while let Some(&(_, _, i)) = w.clock.entries.first().filter(|e| e.0 <= end) {
            let p = &w.people[i];
            let alive = p.health > 0;
            let can = p.coins + w.food_funds(i) >= w.price(0) && w.stock[0] > 0;
            let serial = w.serial;
            w.step();
            for e in w.events.iter().rev().take_while(|e| e.id > serial) {
                if e.kind == "killing" {
                    killed += 1;
                    eprintln!(
                        "{seed} {bid} {policy:?} minute {} {} killed {} after {:?}",
                        e.at,
                        w.people[e.actor].name,
                        w.people[e.target.unwrap()].name,
                        w.events
                            .iter()
                            .rev()
                            .skip_while(|x| x.id >= e.id)
                            .take(3)
                            .map(|x| &x.kind)
                            .collect::<Vec<_>>()
                    );
                }
                if e.kind == "bought bread for home" {
                    packed += 1;
                }
                if alive
                    && i > 0
                    && w.people[i].health == 0
                    && e.actor == i
                    && e.kind == "starvation damage"
                {
                    starved += 1;
                    funded += i64::from(can);
                }
            }
            let n = w.ledger.sequence() - last;
            assert!(n <= w.ledger.recent().len() as u64);
            for tx in w.ledger.recent().iter().rev().take(n as usize) {
                let leg = tx.first;
                match tx.reason {
                    Reason::Purchase
                        if tx.second.is_some_and(|l| l.asset == Asset::Good(0))
                            && matches!(leg.from, Entity::Resident(_)) =>
                    {
                        purchases += 1
                    }
                    Reason::FoodDraw => {
                        draws += leg.amount;
                        if leg.to == Entity::Resident(32) {
                            edith += leg.amount;
                        }
                    }
                    Reason::Contribution if leg.from == Entity::Resident(2) => {
                        william += leg.amount
                    }
                    Reason::Payroll => {
                        if let Entity::Resident(j) = leg.to {
                            workers.insert(j);
                        }
                    }
                    _ => {}
                }
            }
            last += n;
        }
        w.advance(end - w.clock.now);
        w.check();
        let mut homes = BTreeMap::new();
        let mut wallets = vec![];
        for (i, p) in w
            .people
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, p)| p.health > 0)
        {
            wallets.push(p.coins);
            let key = if w.society.as_ref().unwrap().families[i] == House::Lodger {
                (p.home, i)
            } else {
                (p.home, 0)
            };
            let entry = homes.entry(key).or_insert((w.food_funds(i), false));
            entry.0 += p.coins;
            entry.1 |= p.coins + w.food_funds(i) >= w.price(0);
        }
        wallets.sort();
        assert_eq!(wallets.len() + starved + killed, 49);
        let mut wealth: Vec<_> = homes.values().map(|v| v.0).collect();
        wealth.sort();
        let firms: Vec<_> = w
            .town
            .as_ref()
            .unwrap()
            .properties
            .iter()
            .filter_map(|p| p.company.as_ref())
            .collect();
        let profit: i64 = firms
            .iter()
            .map(|f| f.total.profit() + f.today.profit())
            .sum();
        let median = |v: &Vec<i64>| v.get(v.len() / 2).copied().unwrap_or_default();
        let total: i64 = wealth.iter().sum();
        let shared: i64 = w.finances.as_ref().map_or(0, |f| f.balances().iter().sum());
        println!(
            "{seed},{bid},{policy:?},{day},{},{starved},{killed},{funded},{},{},{},{},{},{},{total},{shared},{purchases},{draws},{packed},{},{},{},{},{profit},{william},{edith},{}",
            wallets.len(),
            homes.len(),
            homes.values().filter(|v| !v.1).count(),
            median(&wallets),
            wallets.last().unwrap_or(&0),
            median(&wealth),
            wealth.last().unwrap_or(&0),
            w.boundary.as_ref().unwrap().meals,
            workers.len(),
            firms.iter().map(|f| f.staff.len()).sum::<usize>(),
            firms.len(),
            w.people[32].health
        );
    }
}
fn main() {
    println!(
        "seed,bid,policy,day,alive,starved,killed,stocked_affordable_at_death,homes,unable_to_buy,median_person,max_person,median_home,max_home,liquid,shared,purchases,draws,packed,meals,workers,staff,firms,profit,actor2_deposit,actor32_draw,actor32_health"
    );
    for policy in [
        Funding::Individual,
        Funding::TargetWithoutExtraLoaf,
        Funding::Target,
        Funding::Pooled,
    ] {
        let start = std::time::Instant::now();
        for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
            for bid in [1, 6] {
                run(seed, bid, policy)
            }
        }
        eprintln!("{policy:?} {:?}", start.elapsed());
    }
}
