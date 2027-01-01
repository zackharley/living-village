//! Passive turn audit. Keep all diagnostics out of the decision path.
use serde::Serialize;
use serde_json::{Value, json};
use village::*;
#[derive(Default, Serialize, Clone)]
struct Trace {
    hungry: u64,
    empty: u64,
    broke: u64,
    meals: u64,
    labour: u64,
    taken: u64,
    misses: u64,
    last_meal: Option<u64>,
    damage: u64,
    fatal_damage: bool,
    previous_action: String,
    carried: u32,
    last_job: Option<u64>,
    late_minutes: u64,
    death: Option<u64>,
    cash: i64,
    stock: i64,
    price: i64,
}
fn run(seed: u64, case: &str, linked: bool) -> Value {
    let mut w = World::archived_opening(seed, true);
    w.advance(0);
    w.begin_survival("ordinary");
    w.enable_justice();
    let bid = if case == "town" { 1 } else { 6 };
    if linked {
        w.start_archived_integrated_town(bid)
    } else {
        w.start_archived_town(bid)
    }
    let start = w.clock.now;
    let prior = w.planning.plans.clone();
    let initial: Vec<_> = w.people.iter().map(|p| p.coins).collect();
    let mut traces = vec![Trace::default(); w.people.len()];
    let mut closures = vec![];
    let mut competition = [0u64; 2];
    for day in 1..=60 {
        if day == 11 && case == "shock" {
            w.boundary.as_mut().unwrap().buyers[1] = Some(Offer::new(None, 1, DAY, 0, None));
        }
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + day * DAY) {
            let a = w.town.as_ref().unwrap();
            let old = a.ended;
            let sites = &a.properties;
            let offered = |j: usize| {
                sites[j]
                    .company
                    .as_ref()
                    .filter(|f| f.kind == 0)
                    .map_or(0, |f| f.offered)
            };
            let lots = [offered(0), offered(1)];
            let before = w.stock[0];
            let snapshots: [_; 2] = std::array::from_fn(|j| {
                let p = &sites[j];
                p.company.as_ref().map(|f| {
                    (
                        p.generation,
                        f.manager,
                        f.kind,
                        f.cash,
                        f.opening,
                        f.rent,
                        f.total,
                        f.today,
                        f.offered,
                        f.idle,
                    )
                })
            });
            let p = &w.people[i];
            let r = &mut traces[i];
            let serial = w.serial;
            let price = w.price(0);
            let cash = p.coins;
            let alive = p.health > 0;
            if p.health <= 10 {
                r.previous_action.clone_from(&p.activity);
                r.carried = p.inventory[0];
            }
            if alive && p.hunger >= 100 && p.inventory[0] == 0 {
                r.hungry += 1;
                r.empty += u64::from(before == 0);
                r.broke += u64::from(cash < price);
            }
            w.step();
            let a = w.town.as_ref().unwrap();
            if a.ended != old {
                for (j, s) in snapshots.into_iter().enumerate() {
                    if let Some((
                        generation,
                        manager,
                        kind,
                        cash,
                        opening,
                        rent,
                        total,
                        today,
                        left,
                        idle,
                    )) = s
                    {
                        let p = &a.properties[j];
                        if p.generation == generation {
                            continue;
                        }
                        let b = &a.catalog.businesses[kind];
                        let size = &a.catalog.sizes[p.size];
                        let due = rent + (size.overhead * b.overhead_percent + 99) / 100;
                        assert_eq!(cash, opening + total.flow() + today.flow());
                        closures.push(json!({
                            "day":day,"site":p.site,"tenant":w.people[manager].name,
                            "trade":b.name,"cash":cash,"opening":opening,"due":due,
                            "prior_idle":idle,"made":total.made+today.made,
                            "sold":total.sold+today.sold,"unsold":left,
                            "sales":total.sales+today.sales,
                            "bills":total.overhead+today.overhead+total.rent+today.rent,
                            "inputs":total.purchases+today.purchases,"pay":total.wages+today.wages,
                            "rival_sales":competition[j]
                        }));
                        competition[j] = 0;
                    }
                }
                assert_eq!(closures.len() as u64, a.ended);
            } else if before > w.stock[0] && lots[0] > 0 && lots[1] > 0 {
                for j in 0..2 {
                    if lots[j] < lots[1 - j] {
                        let other = a.properties[1 - j].company.as_ref().unwrap();
                        if other.offered < lots[1 - j] {
                            competition[j] += (lots[1 - j] - other.offered) as u64;
                        }
                    }
                }
            }
            let p = &w.people[i];
            if p.activity == "eat" {
                r.meals += 1;
                r.last_meal = Some(t - start);
            }
            if w.planning.market.last_job == Some((t, i)) && p.activity == "market labour" {
                r.labour += 1;
                r.last_job = Some(t - start);
            }
            if p.activity == "looking for work" && p.coins < 3 {
                r.misses += 1;
                if w.planning
                    .market
                    .last_job
                    .is_some_and(|(at, _)| at / 180 == t / 180)
                {
                    r.taken += 1;
                    r.late_minutes += t - w.planning.market.last_job.unwrap().0;
                }
            }
            if w.events
                .iter()
                .rev()
                .take_while(|e| e.id > serial)
                .any(|e| e.kind == "starvation damage" && e.actor == i)
            {
                r.damage += 1;
                r.fatal_damage = p.health == 0;
            }
            if alive && p.health == 0 {
                r.death = Some(t - start);
                r.cash = cash;
                r.stock = before;
                r.price = price;
            }
        }
        w.advance(start + day * DAY - w.clock.now);
        w.check();
    }
    let a = w.town.as_ref().unwrap();
    let people: Vec<_> = w
        .people
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, p)| {
            let m = &a.minds[i];
            let r = &traces[i];
            assert_eq!(r.death.is_some(), p.health == 0);
            let previous = prior.get(&i).map_or(0, |p| p.labour);
            assert_eq!(
                r.labour + previous,
                w.planning.plans.get(&i).map_or(0, |p| p.labour)
            );
            json!({
                "id":i,"name":p.name,"job":JOBS[p.job],
                "family":format!("{:?}",w.society.as_ref().unwrap().families[i]),
                "initial":initial[i],"shifts":m.shifts,"refused":m.refused,
                "requests":w.intents.get(&i).map_or(0,|m|m.requests),
                "previous_jobs":previous,"trace":r
            })
        })
        .collect();
    json!({"seed":seed,"case":case,"rules":if linked{3}else{0},"people":people,"closures":closures})
}
fn main() {
    for seed in [53, 7, 2, 9, 44, 0, 1, 3, 4, 5] {
        for case in ["town", "premium", "shock"] {
            for linked in [true, false] {
                println!("{}", run(seed, case, linked));
            }
        }
    }
}
