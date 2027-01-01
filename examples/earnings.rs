//! Follow the unmodified playable warmup. One fixed-size account per resident.
use village::*;
#[derive(Default, Clone, Copy)]
struct Account {
    shifts: i64,
    miss: u64,
    first_month_misses: u64,
    first: Option<(u64, usize)>,
    earned: i64,
    paid: i64,
    received: i64,
    food: i64,
    meals: i64,
    tools: i64,
    labour: i64,
    credit: i64,
}
fn goods(w: &World) -> [i64; 12] {
    let mut g = w.stock;
    for p in &w.people {
        for (a, b) in g.iter_mut().zip(p.inventory) {
            *a += i64::from(b);
        }
    }
    g[9] += w
        .planning
        .plans
        .values()
        .map(|p| i64::from(p.kits))
        .sum::<i64>();
    g
}
fn main() {
    println!(
        "seed,id,name,trade,start,day1,day30,day179_field,prestage,opening,shifts,missed,first_miss_min,holder,wages_after_debt,commission_paid,commission_received,bread_cost,meals,tool_cost,market_pay,net_credit,missed_by_day30"
    );
    for seed in 0..std::env::args().nth(1).map_or(100, |s| s.parse().unwrap()) {
        let mut w = World::new(seed, 50);
        for p in &mut w.people {
            p.remember_duties = true;
        }
        let balance = |w: &World| w.people.iter().map(|p| p.coins).collect::<Vec<_>>();
        let mut snapshots = vec![balance(&w)];
        let mut a = [Account::default(); 50];
        let mut expected = goods(&w);
        let mut treasury = w.treasury;
        for stop in [DAY, 30 * DAY, 179 * DAY + 600, 180 * DAY + 600] {
            while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= stop) {
                let p = &w.people[i];
                let (job, debt, bread, employer) = (p.job, p.debt, p.inventory[0], p.employer);
                let (old, miss, holder, stock, price, output) = (
                    w.export_income,
                    w.plane.missed,
                    w.plane.holder(),
                    w.stock[0],
                    w.price(0),
                    w.output[job],
                );
                let tool_state = |w: &World| {
                    i64::from(w.people[i].inventory[9])
                        + w.planning.plans.get(&i).map_or(0, |p| i64::from(p.kits))
                };
                let tool = tool_state(&w);
                let old_stock = w.stock[9];
                let quote = w.price(9);
                let last = w.planning.market.last_job;
                let loan = w.planning.market.advances.get(&i).copied();
                w.step();
                let after = w.planning.market.advances.get(&i).copied();
                if loan != after {
                    if let Some((j, _)) = loan {
                        a[i].credit -= 1;
                        a[j].credit += 1;
                    }
                    if let Some((j, _)) = after {
                        a[i].credit += 1;
                        a[j].credit -= 1;
                    }
                }
                if w.planning.market.last_job != last {
                    a[i].labour += 1;
                    treasury -= 1;
                }
                let bought = if job == 9 && w.export_income > old {
                    0
                } else {
                    old_stock - w.stock[9]
                };
                let used = tool + bought - tool_state(&w);
                assert!((0..=1).contains(&used));
                expected[9] -= used;
                a[i].tools += bought * quote;
                treasury += bought * quote;
                let sold = w.export_income - old;
                let before = treasury;
                if w.plane.missed > miss {
                    a[i].miss += 1;
                    if t <= 30 * DAY {
                        a[i].first_month_misses += 1;
                    }
                    if a[i].first.is_none() {
                        // Isolate only immediate feasibility after the failed attempt.
                        assert!(
                            matches!(w.plane.location,Location::Using{actor} if Some(actor)==holder && actor!=i)
                        );
                        let mut probe = w.clone();
                        assert!(!probe.work(i));
                        let mut free = w.clone();
                        free.plane.location = Location::Bench;
                        assert!(free.work(i));
                    }
                    a[i].first.get_or_insert((t, holder.unwrap_or(0)));
                }
                if sold > 0 {
                    a[i].shifts += 1;
                    let wage = 2 - debt.min(1);
                    a[i].earned += wage;
                    treasury += sold - wage;
                    expected[job] += (w.output[job] - output) as i64 - sold;
                    if let Some(j) = employer {
                        a[i].paid += 1;
                        a[j].received += 1;
                    }
                } else {
                    let bought = stock - w.stock[0];
                    let gift = i64::from(w.people[i].inventory[0] > bread && bought == 0);
                    if gift > 0 {
                        assert_eq!(w.events.back().unwrap().kind, "shared bread");
                    }
                    let meals =
                        gift + i64::from(bread) + bought - i64::from(w.people[i].inventory[0]);
                    assert!(
                        (0..=1).contains(&bought) && (0..=1).contains(&meals),
                        "{seed} {i} {t} {bought} {meals} {}",
                        w.people[i].activity
                    );
                    a[i].food += bought * price;
                    treasury += bought * price;
                    a[i].meals += meals;
                    expected[0] -= meals;
                }
                assert_eq!(
                    treasury, w.treasury,
                    "{t} {i} {before} {} {:?}",
                    w.people[i].activity, w.stock
                );
            }
            w.clock.now = stop;
            assert_eq!(treasury, w.treasury);
            assert_eq!(expected, goods(&w));
            for (i, p) in w.people.iter().enumerate() {
                let x = a[i];
                assert_eq!(
                    p.coins,
                    snapshots[0][i] + x.earned - x.paid + x.received - x.food - x.tools
                        + x.labour
                        + x.credit,
                    "seed {seed} actor {i}"
                );
            }
            snapshots.push(balance(&w));
            if stop == 179 * DAY + 600 {
                w.enable_field();
            }
        }
        w.scenario("control");
        w.body = Some([-7.55, -1.05]);
        assert!(
            serde_json::to_vec(&w).unwrap()
                == serde_json::to_vec(&World::archived_opening(seed, true)).unwrap()
        );
        for (i, p) in w.people.iter().enumerate().skip(1) {
            let x = a[i];
            let (t, h) = x.first.map_or((String::new(), String::new()), |(t, h)| {
                (t.to_string(), h.to_string())
            });
            let cash = snapshots
                .iter()
                .map(|v| v[i].to_string())
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "{seed},{i},{},{},{cash},{},{},{},{t},{h},{},{},{},{},{},{},{},{},{}",
                p.name,
                JOBS[p.job],
                p.coins,
                x.shifts,
                x.miss,
                x.earned,
                x.paid,
                x.received,
                x.food,
                x.meals,
                x.tools,
                x.labour,
                x.credit,
                x.first_month_misses
            );
        }
    }
}
