//! Matched ordinary villages. The only annualized rates are those explicitly configured.
use village::*;
fn main() {
    println!(
        "seed,case,day,good,opening,produced,imported,used,exported,rejected,closing,market,receipts,spent,treasury,cash,gaps,deaths,matilda"
    );
    for seed in [53, 7, 44] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        let start = base.clock.now;
        for arm in [
            "control",
            "no_boards",
            "weekly",
            "closed",
            "empty",
            "limited",
            "open",
        ] {
            let mut w = base.clone();
            let mut b = Boundary::default();
            match arm {
                "no_boards" => b.buyers[1] = Some(Offer::new(Some(0), 1, 0, start, None)),
                "weekly" => b.buyers[1] = Some(Offer::new(Some(50), 1, 7 * DAY, start, None)),
                "closed" => {
                    b.buyers.fill(Some(Offer::new(Some(0), 1, 0, start, None)));
                    b.suppliers = b.buyers;
                }
                "empty" | "limited" | "open" => {
                    w.stock[9] = 0;
                    b.suppliers[9] = Some(Offer::new(
                        match arm {
                            "empty" => Some(0),
                            "limited" => Some(5),
                            _ => None,
                        },
                        2,
                        7 * DAY,
                        start,
                        None,
                    ));
                }
                _ => {}
            }
            w.boundary = Some(Box::new(b));
            let (cash, opening) = w.accounts();
            let output = w.output;
            let mut gaps = 0;
            for hour in 1..=90 * 24 {
                w.advance(60);
                w.restock(9, 50);
                let (money, goods) = w.accounts();
                let b = w.boundary.as_ref().unwrap();
                let s = w.society.as_ref().unwrap();
                let mut used = b.ingredients;
                used[0] += b.meals;
                used[9] += b.tools_used;
                assert_eq!(
                    money,
                    cash + b.receipts.iter().sum::<i64>()
                        - b.costs.iter().sum::<i64>()
                        - s.imports / 2 * 3,
                    "cash {seed} {arm} {hour}"
                );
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
                for g in 0..12 {
                    let produced = (w.output[g] - output[g]) as i64;
                    let imports = b.imports[g] + if g == 0 { s.imports } else { 0 };
                    let spent = b.costs[g] + if g == 0 { s.imports / 2 * 3 } else { 0 };
                    assert_eq!(
                        goods[g],
                        opening[g] + produced + imports - used[g] - b.exports[g] - b.withdrawn[g],
                        "good {g} {seed} {arm} {hour}"
                    );
                    if hour % 24 == 0 && [1, 7, 30, 60, 90].contains(&(hour / 24)) {
                        println!(
                            "{seed},{arm},{},{},{},{produced},{imports},{},{},{},{},{},{},{spent},{},{money},{gaps},{},{}",
                            hour / 24,
                            GOODS[g],
                            opening[g],
                            used[g],
                            b.exports[g],
                            b.rejected[g],
                            goods[g],
                            w.stock[g],
                            b.receipts[g],
                            w.treasury,
                            w.people[1..].iter().filter(|p| p.health == 0).count(),
                            if seed == 53 {
                                w.people[8].coins.to_string()
                            } else {
                                String::new()
                            }
                        );
                    }
                }
            }
            w.check();
            if arm == "control" {
                let mut plain = base.clone();
                plain.advance(90 * DAY);
                w.boundary = None;
                assert!(serde_json::to_vec(&plain).unwrap() == serde_json::to_vec(&w).unwrap());
            }
        }
    }
}
