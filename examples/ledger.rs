//! Stream receipts as they happen. Reconcile every cash balance against its
//! opening value plus recorded transfers. The game only retains a short tail.
use Entity::*;
use std::collections::HashMap;
use village::{
    economy::{Asset, Entity},
    *,
};

fn balances(w: &World) -> HashMap<Entity, i64> {
    let mut result: HashMap<_, _> = w
        .people
        .iter()
        .enumerate()
        .map(|(i, p)| (Resident(i), p.coins))
        .collect();
    if let Some(f) = &w.finances {
        for (h, &n) in f.balances().iter().enumerate() {
            result.insert(Household(h), n);
        }
    }
    result.insert(Village, w.treasury);
    result.insert(Relief, w.society.as_ref().unwrap().fund);
    for p in &w.town.as_ref().unwrap().properties {
        if let Some(f) = &p.company {
            result.insert(
                Business {
                    site: p.site,
                    generation: p.generation,
                },
                f.cash,
            );
        }
    }
    result
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let arg = |i: usize, d: u64| args.get(i).map_or(d, |s| s.parse().unwrap());
    let mut w = World::playable(arg(1, 53), arg(2, 6) as u32);
    let days = arg(3, 1);
    let person = args.get(4).map(|s| Resident(s.parse().unwrap()));
    let mut expected = balances(&w);
    let opening = w.ledger.sequence();
    let mut last = opening;
    let mut printed = 0;
    for d in 1..=days {
        let end = d * DAY;
        while w.clock.entries.first().is_some_and(|e| e.0 <= end) {
            w.step();
            let count = (w.ledger.sequence() - last) as usize;
            let recent = w.ledger.recent();
            for tx in recent
                .iter()
                .skip(recent.len().checked_sub(count).expect("receipt gap"))
            {
                last += 1;
                assert_eq!(last, tx.id);
                let mut selected = false;
                for leg in std::iter::once(tx.first).chain(tx.second) {
                    selected |= person.is_none_or(|p| leg.from == p || leg.to == p);
                    if leg.asset == Asset::Coin {
                        *expected.entry(leg.from).or_default() -= leg.amount;
                        *expected.entry(leg.to).or_default() += leg.amount;
                    }
                }
                if selected {
                    println!("{}", serde_json::to_string(tx).unwrap());
                    printed += 1;
                }
            }
        }
        w.advance(end - w.clock.now);
        w.check();
        let actual = balances(&w);
        for id in actual
            .keys()
            .chain(expected.keys())
            .filter(|id| **id != External)
        {
            assert_eq!(
                expected.get(id).copied().unwrap_or(0),
                actual.get(id).copied().unwrap_or(0),
                "day {d} {id:?}"
            );
        }
    }
    eprintln!(
        "{} receipts after opening, {printed} selected, {} obligations outstanding, {days} days reconciled",
        last - opening,
        w.ledger.outstanding().count()
    );
}
