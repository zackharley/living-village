use village::*;
fn simulate(base: &World, case: &str, days: u64, policy: u8) {
    let mut w = base.clone();
    let start = w.clock.now;
    if case == "aftermath" {
        assert!(w.damage(Some(0), 1, 100));
        w.advance(0);
    }
    if case == "public" {
        w.shortage("public")
    } else if case == "famine" {
        w.shortage("none")
    } else {
        w.begin_survival("ordinary")
    }
    w.enable_justice();
    w.settle(case);
    w.society.as_mut().unwrap().policy = policy.min(2);
    w.society.as_mut().unwrap().disabled_risk = case == "public" && policy == 3;
    if case == "vacancy" {
        w.society.as_mut().unwrap().reeve = None;
    }
    let output = w.output;
    let mut last = [start; 50];
    let mut dwell = [[0u64; 7]; 50];
    let mut gap = 0;
    let (mut meals, mut asleep, mut visits, mut work, mut high, mut attacks) =
        (0u64, 0, 0, 0, 0, 0);
    let mut reopen = None;
    while let Some(&(t, _, i)) = w
        .clock
        .entries
        .first()
        .filter(|e| e.0 <= start + days * DAY)
    {
        let h = w.people[i].hunger;
        let coins = w.people[i].coins;
        let serial = w.serial;
        w.step();
        for e in w.events.iter().rev().take((w.serial - serial) as usize) {
            if case == "aftermath"
                && w.seed == 44
                && (e.kind.starts_with("estate")
                    || matches!(
                        e.kind.as_str(),
                        "burial"
                            | "joined workshop"
                            | "left service"
                            | "scene cleared"
                            | "restitution"
                    ))
            {
                println!(
                    "TRACE,{},{} ,{},{}",
                    t - start,
                    w.people[e.actor].name,
                    e.kind,
                    e.target.map_or(String::new(), |j| w.people[j].name.clone())
                );
            }
            if e.kind == "attack" {
                attacks += 1;
            }
        }
        if reopen.is_none() && w.output[1] > output[1] {
            reopen = Some(t - start);
            if case == "aftermath" && w.seed == 44 {
                println!("TRACE,{},{},first boards,", t - start, w.people[i].name);
            }
        }
        if i == 0 {
            continue;
        }
        let p = &w.people[i];
        gap = gap.max(t - last[i]);
        dwell[i][0] = dwell[i][0].max(t - last[i]);
        dwell[i][1] += u64::from(p.hunger >= 120);
        dwell[i][2] += u64::from(p.activity == "sleep");
        dwell[i][3] += u64::from(p.activity == "visit");
        if matches!(p.activity.as_str(), "work" | "market labour") {
            dwell[i][4] += 1;
            dwell[i][5] += (p.coins - coins).max(0) as u64;
        }
        if p.activity == "eat" || p.hunger < h {
            meals += 1;
            dwell[i][6] += 1;
            last[i] = t;
        }
        high += usize::from(p.hunger >= 120);
        match p.activity.as_str() {
            "sleep" => asleep += 1,
            "visit" => visits += 1,
            "work" | "market labour" => work += 1,
            _ => (),
        }
    }
    let s = w.society.as_ref().unwrap();
    assert_eq!(s.fund + s.paid, s.taxes);
    assert_eq!(
        s.reserve as u64 + s.aid,
        s.donated + s.bought + s.imports as u64
    );
    assert!(w.stock.iter().all(|&x| x >= 0));
    w.check();
    if case == "village" && days == 90 {
        for home in 15..w.places.len() {
            let mut stats = [0u64; 7];
            let mut min_health = 100;
            let mut open = 0;
            for (i, p) in w
                .people
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, p)| p.home == home)
            {
                min_health = min_health.min(p.health);
                open += usize::from(s.debts[i].is_some());
                stats[0] = stats[0].max(dwell[i][0]);
                for j in 1..7 {
                    stats[j] += dwell[i][j]
                }
            }
            println!(
                "HOME,{},{},{},{},{}",
                w.seed,
                home - 14,
                min_health,
                open,
                stats.map(|x| x.to_string()).join(",")
            );
        }
    }
    let dead = w.people.iter().filter(|p| p.health == 0).count();
    let mut row = vec![
        w.seed.to_string(),
        case.into(),
        days.to_string(),
        policy.to_string(),
    ];
    macro_rules! cols{($($x:expr),*)=>{$(row.push($x.to_string());)*}}
    cols!(
        dead,
        meals,
        gap,
        high,
        asleep,
        visits,
        work,
        w.output[0] - output[0],
        w.output[1] - output[1],
        reopen.map_or(-1, |n| n as i64),
        s.burials,
        s.hired,
        s.trainees,
        s.shared,
        s.issued,
        s.returned,
        s.late,
        s.reconsidered,
        attacks,
        s.taxes,
        s.fund,
        s.elections,
        s.hearings,
        s.dismissed,
        s.repaid,
        s.donated,
        s.imports,
        s.aid,
        s.orders.len(),
        s.dropped
    );
    println!("{}", row.join(","));
}
fn main() {
    println!(
        "seed,case,days,policy,deaths,meals,longest_gap_minutes,high_turns,sleep,visits,work,baked,boards,first_board_minute,burials,hires,trainees,pantry,loans,returns,late,reconsidered,attacks,dues,fund,successions,hearings,closed,restitution,donations,imports,aid,orders,dropped"
    );
    let n = std::env::args().nth(1).map_or(100, |s| s.parse().unwrap());
    for seed in 0..n {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        simulate(&w, "village", 90, 2);
        if seed < 10 || seed == 44 {
            for case in [
                "aftermath",
                "mill",
                "buffered",
                "vacancy",
                "winter",
                "famine",
            ] {
                simulate(&w, case, if case == "famine" { 7 } else { 14 }, 2);
            }
            for k in [2, 3] {
                simulate(&w, "public", 3, k);
            }
            for p in 0..2 {
                simulate(&w, "winter", 14, p);
            }
        }
        if [7, 44].contains(&seed) {
            simulate(&w, "village", 365, 2);
        }
    }
}
