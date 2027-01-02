//! Stream receipts before rotation. Aggregate by actual payer, recipient and reason.
#[path = "support/balances.rs"]
mod accounts;
use accounts::balances;
use std::collections::{BTreeMap, HashMap, HashSet};
use village::{
    economy::{
        Asset,
        Entity::{self, *},
        Reason::*,
    },
    *,
};
fn run(seed: u64, bid: u32, arm: &str, edges: bool) {
    let mut p = ServicePolicy::default();
    match arm {
        "low" => {
            p.income_percent = 20;
            p.savings_percent = 1
        }
        "high" => {
            p.income_percent = 90;
            p.savings_percent = 15
        }
        "imports" => p.imports_percent = 75,
        _ => {}
    }
    let mut w = if arm == "off" {
        World::with_finances(seed, bid, Funding::Target)
    } else {
        World::with_services(seed, bid, p)
    };
    let mut cash = balances(&w);
    let mut seq = w.ledger.sequence();
    let mut graph = BTreeMap::new();
    let mut sources: HashMap<Entity, i64> = HashMap::new();
    let mut paid = HashSet::new();
    let mut commissioned = HashSet::new();
    let mut last = HashMap::new();
    let mut earnings = vec![HashSet::new(); w.people.len()];
    let (
        mut orders,
        mut jobs,
        mut refunds,
        mut wages,
        mut leakage,
        mut bread,
        mut inbound,
        mut outbound,
        mut volume,
        mut stock,
    ) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    for day in 1..=180 {
        let end = day * DAY + 600;
        while w.clock.entries.first().is_some_and(|e| e.0 <= end) {
            w.step();
            let recent = w.ledger.recent();
            let n = (w.ledger.sequence() - seq) as usize;
            for tx in recent
                .iter()
                .skip(recent.len().checked_sub(n).expect("receipt gap"))
            {
                seq += 1;
                assert_eq!(seq, tx.id);
                for l in std::iter::once(tx.first)
                    .chain(tx.second)
                    .filter(|l| l.asset == Asset::Coin)
                {
                    let x = l.amount;
                    *cash.entry(l.from).or_default() -= x;
                    *cash.entry(l.to).or_default() += x;
                    if edges {
                        *graph
                            .entry(format!("{:?} -> {:?} ({:?})", l.from, l.to, tx.reason))
                            .or_insert(0i64) += x;
                    }
                    if l.from == External {
                        inbound += x
                    } else if l.to == External {
                        outbound += x
                    } else {
                        volume += x;
                    }
                    last.insert(l.from, tx.minute);
                    match tx.reason {
                        ServiceOrder => orders += x,
                        ServiceRefund => refunds += x,
                        ServiceImports => leakage += x,
                        Purchase
                            if tx.second.is_some_and(|a| a.asset == Asset::Good(0))
                                && matches!(l.from, Resident(_)) =>
                        {
                            bread += 1
                        }
                        ServicePay | Payroll | Casual => {
                            let Resident(i) = l.to else { unreachable!() };
                            *sources.entry(l.from).or_default() += x;
                            earnings[i].insert(l.from);
                            if tx.reason == ServicePay {
                                jobs += 1;
                                wages += x;
                                commissioned.insert(i);
                            } else {
                                paid.insert(i);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        w.advance(end - w.clock.now);
        w.check();
        let actual = balances(&w);
        for id in actual
            .keys()
            .chain(cash.keys())
            .filter(|id| **id != External)
        {
            assert_eq!(
                cash.get(id).copied().unwrap_or_default(),
                actual.get(id).copied().unwrap_or_default(),
                "{seed} {bid} {arm} day {day} {id:?}"
            );
        }
        let money = actual.values().sum::<i64>();
        assert_eq!(w.accounts().0, money);
        stock += money;
        let pending = w.services.as_ref().map_or(0, |s| s.balance());
        assert_eq!(orders - refunds, wages + leakage + pending);
        if !edges && matches!(day, 7 | 30 | 180) {
            let mut homes: BTreeMap<_, HashSet<Entity>> = BTreeMap::new();
            let mut alive = 0;
            for (i, r) in w
                .people
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, r)| r.health > 0)
            {
                alive += 1;
                let key = (
                    r.home,
                    if w.society.as_ref().unwrap().families[i] == House::Lodger {
                        i
                    } else {
                        0
                    },
                );
                homes.entry(key).or_default().extend(&earnings[i]);
            }
            let (expired, cancelled) = w
                .services
                .as_ref()
                .map_or((0, 0), |s| (s.expired, s.cancelled));
            let idle = actual
                .iter()
                .filter(|(k, _)| last.get(k).copied().unwrap_or(0) + 30 * DAY <= end)
                .map(|(_, v)| v)
                .sum::<i64>();
            println!(
                "{seed},{bid},{arm},{day},{alive},{orders},{refunds},{expired},{cancelled},{pending},{jobs},{wages},{leakage},{},{},{bread},{inbound},{outbound},{volume},{money},{stock},{idle},{},{},{},{},{}",
                commissioned.len(),
                commissioned.difference(&paid).count(),
                sources.values().max().unwrap_or(&0),
                sources.values().sum::<i64>(),
                homes.len(),
                homes.values().filter(|v| v.is_empty()).count(),
                homes.values().filter(|v| v.len() > 1).count()
            );
        }
    }
    for (edge, x) in graph {
        println!("{x}\t{edge}")
    }
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() > 1 {
        return run(
            args[1].parse().unwrap(),
            args[2].parse().unwrap(),
            "standard",
            true,
        );
    }
    println!(
        "seed,bid,arm,day,alive,ordered,refunded,expired,cancelled,escrow,jobs,service_pay,service_imports,workers,only_services,bread,external_in,external_out,domestic_volume,cash,cash_days,idle30,largest_payer,earned,homes,no_earner,multiple_sources"
    );
    for arm in ["off", "low", "standard", "high", "imports"] {
        for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
            for bid in [1, 6] {
                run(seed, bid, arm, false)
            }
        }
    }
}
