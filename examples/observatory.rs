use village::*;
fn main() {
    println!(
        "seed,case,hour,activity_now,ever_activity,ever_money,ever_hunger,ever_either,ever_bread,boards,iron,bread,hurt,dead,reports,aware,board_total,board_other"
    );
    for seed in 0..100 {
        let mut w = World::new(seed, 50);
        w.advance(180 * DAY + 600);
        for case in ["trust", "buffer", "murder"] {
            let mut a = w.clone();
            let mut b = w.clone();
            if case != "murder" {
                a.stage_market("credit");
                a.people[3].tie(5).trust = 60;
                b = a.clone();
                b.people[3].tie(5).trust = 59;
            } else {
                a.scenario("witness");
                b.scenario("control");
            }
            let mut flags = [0u8; 50];
            for h in 1..=720 {
                if case == "buffer" {
                    for v in [&mut a, &mut b] {
                        v.stock[0] = v.stock[0].max(150)
                    }
                }
                for (side, v) in [&mut a, &mut b].into_iter().enumerate() {
                    if case != "murder" && matches!(seed, 6 | 7) {
                        trace(v, case, side)
                    } else {
                        v.advance(60)
                    }
                }
                let mut n = 0;
                for i in 1..50 {
                    if if case != "murder" {
                        [2, 3, 5].contains(&i)
                    } else {
                        i == 1
                    } {
                        continue;
                    }
                    let x = &a.people[i];
                    let y = &b.people[i];
                    if x.site != y.site
                        || x.destination != y.destination
                        || x.activity != y.activity
                    {
                        flags[i] |= 1;
                        n += 1
                    }
                    if x.coins != y.coins {
                        flags[i] |= 2
                    }
                    if x.hunger != y.hunger {
                        flags[i] |= 4
                    }
                    if x.inventory[0] != y.inventory[0] {
                        flags[i] |= 8
                    }
                }
                if [1, 24, 168, 720].contains(&h) {
                    a.check();
                    b.check();
                    let count = |k: u8| flags.iter().filter(|&&v| v & k != 0).count();
                    let diff = |j: usize| a.output[j] as i64 - b.output[j] as i64;
                    let hurt = a.people.iter().skip(2).filter(|p| p.health < 100).count();
                    let dead = a.people.iter().skip(2).filter(|p| p.health == 0).count();
                    let aware = a
                        .people
                        .iter()
                        .skip(2)
                        .filter(|p| p.beliefs.iter().any(|m| m.victim == 1))
                        .count();
                    println!(
                        "{seed},{case},{h},{n},{},{},{},{},{},{},{},{},{hurt},{dead},{},{aware},{},{}",
                        count(1),
                        count(2),
                        count(4),
                        count(3),
                        count(8),
                        diff(1),
                        diff(2),
                        diff(0),
                        a.reports.len(),
                        a.output[1] - w.output[1],
                        b.output[1] - w.output[1]
                    );
                }
            }
        }
    }
}

// Observe the same turns as advance(), including ordinary actions omitted from event history.
fn trace(w: &mut World, case: &str, side: usize) {
    let end = w.clock.now + 60;
    let mut rows = Vec::new();
    while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= end) {
        let p = &w.people[i];
        let (coins, hunger, stock, tools, output) =
            (p.coins, p.hunger, w.stock[0], w.stock[9], w.output[p.job]);
        let loan = w.planning.market.advances.contains_key(&i);
        w.step();
        let p = &w.people[i];
        let mut actions = vec![];
        if w.stock[0] < stock {
            actions.push(format!(
                "Bought bread for {} and ate",
                if stock < 50 { 3 } else { 1 }
            ));
        } else if p.activity == "no food" {
            actions.push(
                if stock == 0 {
                    "No food · stall empty"
                } else {
                    "No food · short of coins"
                }
                .into(),
            );
        } else if p.activity == "eat" {
            actions.push("Ate stored bread".into());
        }
        if w.stock[9] < tools {
            if !loan && w.planning.market.advances.contains_key(&i) {
                actions.push(format!(
                    "Borrowed 1 from {}",
                    w.people[w.planning.market.advances[&i].0].name
                ));
            }
            actions.push("Bought tools".into());
        }
        if w.output[p.job] > output {
            actions.push(format!(
                "Made {} {}",
                w.output[p.job] - output,
                GOODS[p.job]
            ));
        }
        if loan && !w.planning.market.advances.contains_key(&i) {
            actions.push("Repaid advance".into());
        }
        if let Some(d) = p.destination {
            actions.push(format!(
                "To {} · {}",
                w.places[d],
                if p.activity == "travel" {
                    ACTIONS[p.plan]
                } else {
                    &p.activity
                }
            ));
        }
        if actions.is_empty() || p.activity == "market labour" {
            actions.push(p.activity.clone());
        }
        rows.push(serde_json::json!([
            t - 180 * DAY,
            i,
            actions.join(" / "),
            stock,
            w.stock[0],
            coins,
            p.coins,
            hunger,
            p.hunger,
            w.places[p.site]
        ]));
    }
    w.clock.now = end;
    use std::io::Write;
    let path = format!("target/actions-{}-{case}-{side}", w.seed);
    let mut file = if end == 180 * DAY + 660 {
        std::fs::File::create(path).unwrap()
    } else {
        std::fs::OpenOptions::new().append(true).open(path).unwrap()
    };
    for row in rows {
        writeln!(file, "{row}").unwrap();
    }
    if end == 180 * DAY + 660 {
        std::fs::write(
            format!("target/cast-{}", w.seed),
            serde_json::to_string(
                &w.people
                    .iter()
                    .map(|p| format!("{} · {}", p.name, JOBS[p.job]))
                    .collect::<Vec<_>>(),
            )
            .unwrap(),
        )
        .unwrap();
    }
}
