//! Paired controls, ownership arrangements and disruptions. Every row is
//! measured at 10 am. Reconcile all actor balances before recording outcomes.
#[path = "support/balances.rs"]
mod accounts;
use accounts::balances;
use village::{
    economy::{Asset, Entity::*, Reason::*},
    town::Ownership::*,
    *,
};

fn trial(seed: u64, bid: u32, arm: &str, trace: bool) {
    let title = match arm {
        "private" | "loss" => Private,
        "family" => Family,
        "single" => Concentrated,
        "mixed" => Mixed,
        _ => Communal,
    };
    let mut w = if arm == "b7" {
        World::with_services(seed, bid, ServicePolicy::default())
    } else {
        World::with_ownership(
            seed,
            bid,
            title,
            !matches!(arm, "retained" | "no_public" | "shock_private"),
        )
    };
    if let Some(o) = w.town.as_mut().unwrap().ownership.as_mut() {
        o.reserve_days = match arm {
            "short" => 3,
            "long" => 14,
            "retained" => 0,
            _ => 7,
        };
    }
    let mut expected = balances(&w);
    let mut seq = w.ledger.sequence();
    let (
        mut payouts,
        mut public,
        mut family,
        mut personal,
        mut paid,
        mut funded,
        mut private,
        mut capital,
        mut imports,
        mut exports,
    ) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let mut no_firm = 0;
    let mut household_receipts = vec![0i64; w.people.len()];
    let mut killed = 0;
    let mut starved = 0;
    let mut induced = 0;
    let mut service_pay = 0;
    let mut last_report = String::new();
    let mut restart = None;
    let mut new_bread = None;
    let mut last_bread = 0;
    let mut no_bakery = None;
    let mut reopening = None;
    let mut richest = 0;
    let mut minimum = 0;
    let mut worker = None;
    let mut first_post = None;
    let mut board_recovery = None;
    let mut base_boards = 0;
    for day in 0..=180 {
        let end = day * DAY + 600;
        if day == 30 {
            if matches!(arm, "shock" | "shock_private" | "permanent") {
                w.boundary.as_mut().unwrap().buyers[1] =
                    Some(Offer::new(Some(0), 1, DAY, w.clock.now, None));
            }
            if arm == "loss" {
                let id = w.town.as_ref().unwrap().properties[0]
                    .company
                    .as_ref()
                    .and_then(|f| {
                        if let Owner::Individual(i) = f.owner {
                            Some(i)
                        } else {
                            None
                        }
                    });
                if let Some(i) = id {
                    if w.damage(None, i, 1000) {
                        induced += 1;
                    }
                }
            }
        }
        if day == 44 && matches!(arm, "shock" | "shock_private") {
            w.boundary.as_mut().unwrap().buyers[1] =
                Some(Offer::new(None, bid, DAY, w.clock.now, None));
            base_boards = w.output[1];
        }
        while w.clock.entries.first().is_some_and(|e| e.0 <= end) {
            let serial = w.serial;
            w.step();
            for e in w.events.iter().rev().take_while(|e| e.id > serial) {
                match e.kind.as_str() {
                    "killing" => killed += 1,
                    "natural death" => starved += 1,
                    _ => {}
                }
            }
            let recent = w.ledger.recent();
            for tx in recent.iter().skip(
                recent
                    .len()
                    .checked_sub((w.ledger.sequence() - seq) as usize)
                    .expect("receipt gap"),
            ) {
                seq += 1;
                assert_eq!(tx.id, seq);
                for l in std::iter::once(tx.first)
                    .chain(tx.second)
                    .filter(|x| x.asset == Asset::Coin)
                {
                    *expected.entry(l.from).or_default() -= l.amount;
                    *expected.entry(l.to).or_default() += l.amount;
                    if l.from == External {
                        exports += l.amount
                    }
                    if l.to == External {
                        imports += l.amount
                    }
                    if let Resident(i) = l.to {
                        if matches!(tx.reason, FamilyShare | Distribution) {
                            household_receipts[i] += l.amount;
                        }
                    }
                    if tx.reason == ServicePay {
                        service_pay += l.amount;
                    }
                    match tx.reason {
                        Distribution => {
                            payouts += l.amount;
                            match l.to {
                                Village => public += l.amount,
                                Resident(_) => personal += l.amount,
                                FamilyCapital(_) => family += l.amount,
                                _ => unreachable!(),
                            }
                        }
                        Payroll | ServicePay | Casual => paid += l.amount,
                        PublicInvestment => {
                            funded += 1;
                            capital += l.amount;
                            if first_post.is_none() {
                                first_post = Some(day);
                            }
                        }
                        Capital => private += 1,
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
            .chain(expected.keys())
            .filter(|k| **k != External)
        {
            assert_eq!(
                actual.get(id).copied().unwrap_or(0),
                expected.get(id).copied().unwrap_or(0),
                "{seed}/{bid}/{arm}/{day} {id:?}"
            );
        }
        assert_eq!(w.accounts().0, actual.values().sum::<i64>());
        let t = w.town.as_ref().unwrap();
        let o = t.ownership.as_ref();
        let firms: Vec<_> = t
            .properties
            .iter()
            .filter_map(|p| p.company.as_ref())
            .collect();
        let people: Vec<_> = w.people.iter().skip(1).filter(|p| p.health > 0).collect();
        if firms.is_empty() {
            no_firm += 1;
        }
        let bakery = firms.iter().find(|f| f.kind == 0);
        if bakery.is_none() && no_bakery.is_none() {
            no_bakery = Some(day);
            richest = people.iter().map(|p| p.coins).max().unwrap_or(0);
            minimum = t
                .listings
                .iter()
                .filter(|l| l.kind == 0 && l.daily > 0)
                .map(|l| l.capital + l.cost + 3)
                .min()
                .unwrap_or(0);
        }
        if no_bakery.is_some() && bakery.is_some() && reopening.is_none() {
            reopening = Some(day);
            worker = Some(bakery.unwrap().manager);
        }
        if reopening.is_some() && w.output[0] > last_bread && new_bread.is_none() {
            new_bread = Some(day);
        }
        if day >= 44
            && matches!(arm, "shock" | "shock_private")
            && w.output[1] > base_boards
            && board_recovery.is_none()
        {
            board_recovery = Some(day);
        }
        if day >= 1 && last_bread == w.output[0] {
            restart = Some(day);
        }
        last_bread = w.output[0];

        if let Some(o) = o {
            assert_eq!(o.distributions, payouts);
        }
        if trace {
            let report = t
                .properties
                .iter()
                .map(|p| match &p.company {
                    Some(f) => format!(
                        "Site {} {} #{} manager {} ({}) staff {:?} owner {:?}",
                        p.site,
                        t.catalog.businesses[f.kind].name,
                        p.generation,
                        w.people[f.manager].name,
                        if w.people[f.manager].health > 0 {
                            "alive"
                        } else {
                            "vacant"
                        },
                        f.staff,
                        f.owner
                    ),
                    None => format!("Site {} vacant", p.site),
                })
                .collect::<Vec<_>>()
                .join(" | ");
            if report != last_report || matches!(day, 30 | 57 | 90 | 180) {
                println!(
                    "Day {day}  {report}  Bread {}  Treasury {}",
                    w.stock[0], w.treasury
                );
                last_report = report;
            }
            continue;
        }
        if matches!(day, 30 | 57 | 90 | 180) {
            assert_eq!(people.len() + killed + starved + induced, 49);
            let mut homes = std::collections::BTreeMap::new();
            for (i, p) in w
                .people
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, p)| p.health > 0)
            {
                let key = (p.home, if w.member_home(i).is_none() { i } else { 0 });
                let entry = homes.entry(key).or_insert((false, false));
                entry.0 |= p.coins + w.food_funds(i) >= w.price(0);
                entry.1 |= household_receipts[i] > 0;
            }
            let homes_alive = homes.len();
            let cannot_buy = homes.values().filter(|v| !v.0).count();
            let received = homes.values().filter(|v| v.1).count();
            let shared: i64 = w.finances.as_ref().unwrap().balances().iter().sum();
            let fmt = |d: Option<u64>| d.map_or(-1, |d| d as i64);
            let money: i64 = people.iter().map(|p| p.coins).sum();
            let tills: i64 = firms.iter().map(|f| f.cash).sum();
            let staff: usize = firms.iter().map(|f| f.staff.len()).sum();
            println!(
                "{seed},{bid},{arm},{day},{},{},{staff},{},{},{},{money},{tills},{public},{personal},{family},{paid},{funded},{capital},{private},{},{},{},{no_firm},{},{richest},{minimum},{},{},{},{},{},{},{},{imports},{exports},{},{homes_alive},{cannot_buy},{received},{shared},{service_pay},{starved},{killed},{induced}",
                people.len(),
                firms.len(),
                w.stock[0],
                w.output[0],
                w.treasury,
                t.ended,
                o.map_or(0, |o| o.successions),
                o.map_or(0, |o| o.written_off),
                fmt(no_bakery),
                fmt(reopening),
                fmt(new_bread),
                worker.unwrap_or(0),
                fmt(first_post),
                fmt(board_recovery),
                o.map_or(0, |o| o.offers_seen),
                o.map_or(0, |o| o.affordable),
                fmt(restart)
            );
        }
    }
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() == 4 {
        return trial(
            args[1].parse().unwrap(),
            args[2].parse().unwrap(),
            &args[3],
            true,
        );
    }
    println!(
        "seed,bid,arm,day,alive,firms,staff,bread,produced,treasury,wallets,tills,public_draw,private_draw,family_draw,earned,public_openings,public_capital,private_openings,closed,successions,unpaid_loss,empty_days,first_no_bakery,richest,minimum,first_reopened,first_new_bread,new_manager,first_public,boards_resume,positive_visits,affordable_visits,imports,exports,last_flat_day,homes,cannot_buy,receiving_homes,food_funds,services,natural_deaths,killed,induced"
    );
    for arm in [
        "b7",
        "retained",
        "no_public",
        "village",
        "private",
        "family",
        "single",
        "mixed",
        "short",
        "long",
        "loss",
        "shock",
        "shock_private",
        "permanent",
    ] {
        for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
            for bid in [1, 6] {
                if bid == 1 && matches!(arm, "shock" | "shock_private" | "permanent") {
                    continue;
                }
                trial(seed, bid, arm, false);
            }
        }
    }
}
