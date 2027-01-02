//! Diagnostic counterfactuals only. No changes to NPC information or live policy.
use std::collections::BTreeMap;
use village::*;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm {
    Base,
    Capacity,
    Family,
    Treasury,
    Rent,
    Capped,
    Dividend,
    Ten,
    Twenty,
    Thirty,
    Hold,
    TenWithoutPayout,
}
use Arm::*;

fn households(w: &World) -> BTreeMap<usize, Vec<usize>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (i, p) in w.people.iter().enumerate().skip(1) {
        if p.health <= 0 {
            continue;
        }
        let key = match w.society.as_ref().unwrap().families[i] {
            House::Dependent(h) | House::Kin(h) => h,
            _ => i,
        };
        groups.entry(key).or_default().push(i);
    }
    groups
}

// Synthetic upper bounds on access, not a feasible delivery mechanism.
// Every payment has a payer and a recipient. Neither can spend future sales.
fn intervene(w: &mut World, arm: Arm, day: u64) -> (i64, i64) {
    let before = w.accounts();
    let (mut rent, mut paid) = (0, 0);
    if arm == Family {
        for ids in households(w).values() {
            let total = ids.iter().map(|&i| w.people[i].coins).sum::<i64>();
            let n = ids.len() as i64;
            for (j, &i) in ids
                .iter()
                .cycle()
                .skip(day as usize % ids.len())
                .take(ids.len())
                .enumerate()
            {
                w.people[i].coins = total / n + i64::from((j as i64) < total % n);
            }
        }
    }
    if matches!(arm, Rent | Capped | Dividend | Ten | Twenty | Thirty | Hold) {
        for p in &mut w.town.as_mut().unwrap().properties {
            if p.owner != Owner::Village {
                continue;
            }
            if let Some(f) = &mut p.company {
                if f.owner != Owner::Village {
                    continue;
                }
                let amount = (f.cash - f.opening).max(0);
                f.today.rent += amount;
                f.cash -= amount;
                rent += amount;
                w.treasury += amount;
            }
        }
    }
    if matches!(arm, Treasury | Rent | Capped) {
        let n = w.people.len() - 1;
        for j in 0..n {
            let i = 1 + (day as usize + j) % n;
            let p = &mut w.people[i];
            if p.health <= 0 {
                continue;
            }
            let amount = (2 - p.coins).max(0).min(w.treasury.max(0));
            w.treasury -= amount;
            p.coins += amount;
            paid += amount;
        }
    }
    if matches!(arm, Dividend | Ten | Twenty | Thirty) {
        // Distribute only today's remittance, without reading anyone's wealth.
        // Rotate the first recipient of indivisible coins.
        let ids: Vec<_> = (1..w.people.len())
            .filter(|&i| w.people[i].health > 0)
            .collect();
        if !ids.is_empty() {
            let n = ids.len() as i64;
            for j in 0..ids.len() {
                let i = ids[(j + day as usize) % ids.len()];
                let amount = rent / n + i64::from((j as i64) < rent % n);
                w.people[i].coins += amount;
                w.treasury -= amount;
                paid += amount;
            }
            assert_eq!(paid, rent);
        }
    }
    assert_eq!(before, w.accounts());
    (rent, paid)
}
fn run(seed: u64, bid: u32, arm: Arm) {
    let mut w = World::with_finances(seed, bid, Funding::Individual);
    if arm == Capacity {
        for s in &mut w.town.as_mut().unwrap().catalog.sizes {
            s.positions *= 2;
        }
    }
    if let Some(limit) = match arm {
        Capped | Ten | TenWithoutPayout => Some(10),
        Twenty => Some(20),
        Thirty => Some(30),
        _ => None,
    } {
        w.boundary.as_mut().unwrap().buyers[1] = Some(Offer::new(Some(limit), bid, DAY, 0, None));
    }
    let (mut rent, mut paid) = (0, 0);
    let mut last = 0;
    let mut jobs = 0;
    let mut stalls = 0;
    let mut deaths = [0; 3];
    let mut meals = 0;
    let mut edith_attempts = 0;
    let mut edith_meals = 0;
    let horizon = if matches!(arm, Dividend | Ten | Twenty | Thirty | TenWithoutPayout) && bid >= 2
    {
        360
    } else {
        180
    };
    for day in 0..=horizon {
        let end = day * DAY + 600;
        while let Some(&(_, _, i)) = w.clock.entries.first().filter(|e| e.0 <= end) {
            let old = &w.people[i];
            let alive = old.health > 0;
            let loss = if w.stock[0] == 0 {
                0
            } else if old.coins < w.price(0) && old.inventory[0] == 0 {
                1
            } else {
                2
            };
            let hunger = old.hunger;
            w.step();
            let p = &w.people[i];
            if alive && i > 0 {
                if p.health <= 0 {
                    deaths[loss] += 1;
                }
                if hunger > 0 && p.hunger == 0 {
                    meals += 1;
                }
                if seed == 53 && bid == 1 && arm == Base && i == 32 {
                    edith_attempts += u64::from(p.activity == "looking for work");
                    edith_meals += u64::from(hunger > 0 && p.hunger == 0);
                    if p.health <= 0 {
                        eprintln!(
                            "{} at {}. Home {}. Wallet {}. Last meal {}. Hunger resets {}. Looking for work {}. Wages {}. Market jobs {}. Market bread {}.",
                            p.name,
                            w.clock.now,
                            p.home,
                            p.coins,
                            last,
                            edith_meals,
                            edith_attempts,
                            w.town.as_ref().unwrap().minds[i].wages,
                            w.planning.plans.get(&i).map_or(0, |a| a.labour),
                            w.stock[0]
                        );
                    }
                    if hunger > 0 && p.hunger == 0 {
                        last = w.clock.now;
                    }
                }
            }
        }
        w.advance(end - w.clock.now);
        w.check();
        let a = w.town.as_ref().unwrap();
        let firms = a
            .properties
            .iter()
            .filter_map(|p| p.company.as_ref())
            .collect::<Vec<_>>();
        for p in &a.properties {
            if let Some(f) = &p.company {
                assert!(f.staff.len() <= a.catalog.sizes[p.size].positions);
                assert!(f.max_attendance <= a.catalog.sizes[p.size].positions);
            }
        }
        jobs += firms.iter().map(|f| f.positions).sum::<usize>();
        stalls += firms.iter().map(|f| f.staff.len()).sum::<usize>();
        if matches!(day, 0 | 7 | 14 | 30 | 90 | 180 | 360) {
            let b = w.boundary.as_ref().unwrap();
            let living = w
                .people
                .iter()
                .skip(1)
                .filter(|p| p.health > 0)
                .collect::<Vec<_>>();
            let wages = a.minds.iter().map(|m| m.wages).sum::<i64>();
            let casual = w.planning.plans.values().map(|p| p.labour).sum::<u64>();
            let groups = households(&w);
            let earned = groups
                .values()
                .filter(|ids| ids.iter().any(|&i| a.minds[i].wages > 0))
                .count();
            let cash = living.iter().map(|p| p.coins).sum::<i64>();
            let broke = living.iter().filter(|p| p.coins < w.price(0)).count();
            let till = firms.iter().map(|f| f.cash).sum::<i64>();
            let alive = living.len();
            assert!(alive + deaths.iter().sum::<usize>() <= 49);
            println!(
                "{seed},{bid},{arm:?},{day},{alive},{cash},{broke},{wages},{casual},{meals},{jobs},{stalls},{},{earned},{till},{},{},{},{},{},{rent},{paid},{},{},{}",
                groups.len(),
                w.treasury,
                b.receipts[1],
                b.costs.iter().sum::<i64>(),
                a.external,
                w.stock[0],
                deaths[0],
                deaths[1],
                49 - alive - deaths[0] - deaths[1]
            );
        }
        if day < horizon {
            let (r, p) = intervene(&mut w, arm, day);
            rent += r;
            paid += p;
        }
    }
}
fn main() {
    println!(
        "seed,bid,arm,day,alive,wallets,cannot_afford,firm_wages,casual,hunger_resets,position_samples,staff_samples,households,households_with_wages,tills,treasury,board_revenue,imports,overhead,bread,extra_rent,transfers,empty_deaths,short_deaths,other_deaths"
    );
    for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
        if std::env::args().nth(1).as_deref() == Some("prices") {
            for bid in 2..=6 {
                run(seed, bid, TenWithoutPayout);
                if bid < 6 {
                    run(seed, bid, Ten);
                }
            }
            continue;
        }
        for bid in [1, 6] {
            for arm in [
                Base, Capacity, Family, Treasury, Hold, Rent, Capped, Dividend, Ten, Twenty, Thirty,
            ] {
                // At one coin no orders are profitable, so a cap is redundant.
                if bid == 1 && matches!(arm, Ten | Twenty | Thirty | Capped) {
                    continue;
                }
                run(seed, bid, arm);
            }
        }
    }
}
