//! Matched M88–90 comparisons with M86 left intact.
use village::*;
fn main() {
    println!(
        "seed,case,day,alive,meals,loaves,boards,empty,product,capital,sales,inputs,payroll,till,rejected,closures,failures,restarts,status"
    );
    for seed in [7, 2, 53, 9, 44, 0, 1, 3, 4, 5] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        base.boundary = Some(Box::default());
        base.productive();
        base.livelihoods();

        for (case, supply, stage, price, capital) in [
            ("control", 5, 86, 1, 0),
            ("accounts", 5, 88, 1, 600),
            ("loss", 5, 90, 1, 600),
            ("bids", 5, 89, 1, 600),
            ("reserve", 5, 90, 1, 600),
            ("ordinary", 20, 90, 1, 600),
            ("premium", 5, 90, 6, 600),
            ("broke", 5, 90, 6, 0),
            ("rescue", 5, 90, 6, 0),
        ] {
            let mut w = base.clone();
            w.production
                .as_mut()
                .unwrap()
                .resources
                .get_mut("woodland")
                .unwrap()
                .daily = supply;
            if price > 1 {
                w.boundary.as_mut().unwrap().buyers[1] =
                    Some(Offer::new(None, price, DAY, 0, None));
            }
            w.enable_skills(Mode::Combined);
            w.open_bakery();
            if stage > 86 {
                assert!(w.found_workshop(
                    Owner::Village,
                    capital,
                    stage >= 89 && case != "loss",
                    stage >= 90
                ));
            }
            let (money, goods) = w.accounts();
            let mut empty = 0;
            for hour in 1..=60 * 24 {
                if case == "rescue" && hour == 241 {
                    assert!(w.recapitalize(1, Owner::Village, 100));
                }
                w.advance(60);
                empty += i64::from(w.stock[0] == 0);
                if hour % 24 != 0 {
                    continue;
                }
                w.check();
                let (cash, end) = w.accounts();
                let b = w.boundary.as_ref().unwrap();
                let s = w.society.as_ref().unwrap();
                let c = w.production.as_ref().unwrap();
                assert_eq!(
                    cash,
                    money + b.receipts.iter().sum::<i64>() - s.imports / 2 * 3
                );
                for g in 0..12 {
                    let used = b.ingredients[g]
                        + c.consumed[g]
                        + match g {
                            0 => b.meals - s.imports,
                            9 => b.tools_used,
                            _ => 0,
                        };
                    assert_eq!(
                        end[g],
                        goods[g] + (w.output[g] - base.output[g]) as i64 - used - b.exports[g]
                    );
                }

                for g in 0..2 {
                    let Some(f) = w.enterprise(g) else { continue };
                    f.check();
                    assert!(f.till >= w.obligations(g));
                    if hour % 720 != 0 {
                        continue;
                    }
                    let o = f.office.clone().unwrap_or_default();
                    let alive = w.people[1..].iter().filter(|p| p.health > 0).count();
                    println!(
                        "{seed},{case},{},{alive},{},{},{},{empty},{g},{},{},{},{},{},{},{},{},{},{:?}",
                        hour / 24,
                        b.meals,
                        w.output[0] - base.output[0],
                        w.output[1] - base.output[1],
                        f.capital,
                        f.sales,
                        f.inputs,
                        f.payroll,
                        f.till,
                        o.rejected,
                        o.closures,
                        o.failures,
                        o.restarts,
                        o.status
                    );
                }
            }
        }
    }
}
