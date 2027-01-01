//! Hourly accounting with matched M70 controls. CSV contains cumulative observations.
use village::*;
fn main() {
    println!(
        "seed,case,day,baked,sales,local_receipts,exported,export_receipts,imports,meals,opening,closing,stall,empty_hours,priced_out_hours,deaths,changes,wood,wood_delivered,foresters,carpenters,wages,one,two,three,four,five,declined,missing,matilda_job,matilda_coins,primary_net,errors,forecasts,recoveries,recovery_minutes,forgotten,pantry_draws,pending_pay,treasury,novice_shifts,regular_shifts,veteran_shifts,novice_pay,regular_pay,veteran_pay"
    );
    for seed in [53, 9, 7, 44, 0, 1, 2, 3, 4, 5, 101, 102, 103] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        base.boundary = Some(Box::default());
        base.productive();
        for case in [
            "original",
            "memory",
            "fixed_pay",
            "offers",
            "combined",
            "undiscounted",
            "pilot",
            "poor_original",
            "poor_combined",
            "poor_reserve",
            "poor_fast_cart",
            "price",
            "payday",
            "private",
            "closed",
            "finite",
            "no_renewal",
            "gift",
        ] {
            if seed >= 100
                && !matches!(
                    case,
                    "original" | "combined" | "poor_original" | "poor_combined"
                )
            {
                continue;
            }
            if case == "gift" && seed != 53 {
                continue;
            }
            let mut w = base.clone();
            if case.starts_with("poor") || case == "no_renewal" {
                w.production
                    .as_mut()
                    .unwrap()
                    .resources
                    .get_mut("woodland")
                    .unwrap()
                    .daily = if case == "no_renewal" { 0 } else { 5 };
            }
            if case == "gift" {
                w.people[0].coins -= 5;
                w.people[8].coins += 5;
            }
            if case == "poor_reserve" {
                w.production
                    .as_mut()
                    .unwrap()
                    .recipes
                    .get_mut("boards")
                    .unwrap()
                    .reserve
                    .insert("wood".into(), 10);
            }
            if matches!(case, "closed" | "finite") {
                w.boundary.as_mut().unwrap().buyers[0] = Some(Offer::new(
                    Some(if case == "closed" { 0 } else { 8 }),
                    4,
                    DAY,
                    w.clock.now,
                    None,
                ));
            }
            w.livelihoods();
            let b = w.book_mut().unwrap();
            b.careers = !matches!(
                case,
                "original" | "poor_original" | "offers" | "poor_reserve" | "poor_fast_cart"
            );
            b.bakery = !matches!(
                case,
                "original" | "poor_original" | "memory" | "poor_reserve" | "poor_fast_cart"
            );
            b.discount = !matches!(case, "undiscounted" | "pilot");
            b.replace_sales = case != "pilot";
            b.variable = case != "fixed_pay";
            b.premium = i64::from(case == "price");
            b.deferred = case == "payday";
            b.sharing = case != "private";
            if case == "poor_fast_cart" {
                b.cart_interval = 60;
            }
            let (cash, goods) = w.accounts();
            let mut empty = 0;
            let mut gaps = 0;
            for hour in 1..=if matches!(case, "poor_combined" | "poor_original") {
                2160
            } else {
                720
            } {
                w.advance(60);
                let (money, end) = w.accounts();
                let s = w.society.as_ref().unwrap();
                let x = w.boundary.as_ref().unwrap();
                let c = w.production.as_ref().unwrap();
                let b = w.living_book().unwrap();
                let made = |g: usize| w.output[g] - base.output[g];
                assert_eq!(
                    money,
                    cash + x.receipts.iter().sum::<i64>() - s.imports / 2 * 3
                );
                for g in 0..12 {
                    let used = x.ingredients[g]
                        + c.consumed[g]
                        + if g == 0 {
                            x.meals - s.imports
                        } else if g == 9 {
                            x.tools_used
                        } else {
                            0
                        };
                    assert_eq!(
                        end[g],
                        goods[g] + made(g) as i64 - used - x.exports[g],
                        "{seed} {case} {hour} {g}"
                    );
                }
                empty += usize::from(w.stock[0] == 0);
                gaps += w.people[1..]
                    .iter()
                    .filter(|p| {
                        p.health > 0
                            && p.hunger >= 110
                            && p.inventory[0] == 0
                            && w.stock[0] > 0
                            && p.coins < w.price(0)
                    })
                    .count();
                if hour % 720 != 0
                    && !(seed == 2
                        && case.starts_with("poor")
                        && hour % 24 == 0
                        && hour >= 20 * 24
                        && hour < 720)
                {
                    continue;
                }
                w.check();
                let workers = |j| {
                    w.people[1..]
                        .iter()
                        .filter(|p| p.health > 0 && p.job == j)
                        .count()
                };
                let dead = w.people[1..].iter().filter(|p| p.health == 0).count();
                let changes = c.workers.iter().map(|a| a.retrained).sum::<u32>();
                let deliveries =
                    s.wood_waiting - base.society.as_ref().unwrap().wood_waiting + x.ingredients[7];
                let sum = |f: fn(&Diary) -> i64| b.diaries.iter().map(f).sum::<i64>();
                let mat = if seed == 53 {
                    format!("{},{}", JOBS[w.people[8].job], w.people[8].coins)
                } else {
                    ",".into()
                };
                let row = [
                    made(0) as i64,
                    b.sales,
                    b.revenue,
                    x.exports[0],
                    x.receipts[0],
                    s.imports,
                    x.meals,
                    goods[0],
                    end[0],
                    w.stock[0],
                    empty as i64,
                    gaps as i64,
                    dead as i64,
                    changes as i64,
                    made(7) as i64,
                    deliveries,
                    workers(7) as i64,
                    workers(1) as i64,
                    b.wages,
                    b.shifts[1] as i64,
                    b.shifts[2] as i64,
                    b.shifts[3] as i64,
                    b.shifts[4] as i64,
                    b.shifts[5] as i64,
                    b.declined as i64,
                    b.inputs_missing as i64,
                ];
                let tail = [
                    sum(|d| d.paid),
                    sum(|d| d.error),
                    sum(|d| d.settled as i64),
                    sum(|d| d.recoveries as i64),
                    sum(|d| d.recovery_minutes as i64),
                    sum(|d| d.omitted as i64),
                    s.shared as i64,
                    sum(|d| d.due),
                    w.treasury,
                    b.by_skill[0] as i64,
                    b.by_skill[1] as i64,
                    b.by_skill[2] as i64,
                    b.skill_pay[0],
                    b.skill_pay[1],
                    b.skill_pay[2],
                ];
                let csv = |a: &[i64]| a.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
                println!(
                    "{seed},{case},{},{},{mat},{}",
                    hour / 24,
                    csv(&row),
                    csv(&tail)
                );
            }
        }
    }
}
