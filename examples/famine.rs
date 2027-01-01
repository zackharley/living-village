//! External supply shocks after warmup. No changes to NPC choices.
use village::*;
fn run(mut w: World, case: &str) {
    let start = w.clock.now;
    let aid = |w: &World| {
        w.intents
            .values()
            .fold((0u64, 0u64), |(a, b), m| (a + m.requests, b + m.help))
    };
    let initial = aid(&w);
    if case != "normal" {
        w.stock[0] = 0;
    }
    if matches!(case, "none" | "uneven") {
        for p in &mut w.people {
            p.inventory[0] = 0;
        }
    }
    if case == "uneven" {
        // Rotate ten personal stores through the 49 NPCs.
        for j in 0..10 {
            w.people[1 + (w.seed as usize + j) % 49].inventory[0] = 6;
        }
    }
    let mut nearby = [false; 50];
    let carried: u32 = w.people.iter().skip(1).map(|p| p.inventory[0]).sum();
    let mut meals = [0; 50];
    let mut severe = [false; 50];
    let (mut attacks, mut killings, mut thefts, mut failed, mut visits, mut work, mut turns) =
        (0, 0, 0, 0, 0, 0, 0);
    let (mut william_fail, mut william_ask, mut william_visits) = (0, 0, 0);
    while let Some(&(_, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + 3 * DAY) {
        if i != 0 && !nearby[i] && w.people[i].hunger >= 120 && w.people[i].inventory[0] == 0 {
            nearby[i] = (1..50).any(|j| w.people[j].inventory[0] > 0 && w.local(i, j));
        }
        let prior = w.serial;
        let stock = w.stock[0];
        let hunger = w.people[i].hunger;
        let requests = w.intents.get(&i).map_or(0, |m| m.requests);
        assert!(w.step());
        if case != "normal" && w.stock[0] > stock {
            w.stock[0] = stock + i64::from(case == "ration");
        }
        assert!(w.serial - prior <= w.events.len() as u64);
        for e in w.events.iter().rev().take((w.serial - prior) as usize) {
            match e.kind.as_str() {
                "attack" => attacks += 1,
                "killing" => killings += 1,
                "theft" => thefts += 1,
                _ => (),
            }
        }
        if i == 0 {
            continue;
        }
        turns += 1;
        let p = &w.people[i];
        severe[i] |= p.hunger >= 120;
        if p.activity == "eat" || p.hunger < hunger {
            meals[i] += 1;
        }
        if p.activity == "no food" {
            failed += 1;
            william_fail += i32::from(i == 2);
        }
        if p.activity == "visit" {
            visits += 1;
            william_visits += i32::from(i == 2);
        }
        if p.activity == "work" || p.activity == "market labour" {
            work += 1;
        }
        if i == 2 {
            william_ask += w.intents.get(&i).map_or(0, |m| m.requests) - requests;
        }
    }
    let (ask, help) = aid(&w);
    let total: i32 = meals.iter().sum();
    let missed = meals[1..].iter().filter(|&&n| n == 0).count();
    let hungry = severe.iter().filter(|&&v| v).count();
    if case == "none" {
        assert_eq!((total, w.stock[0]), (0, 0));
    }
    if matches!(case, "private" | "uneven") {
        assert!(total <= carried as i32);
    }
    let close = nearby.iter().filter(|&&v| v).count();
    println!(
        "{},{case},{carried},{turns},{total},{missed},{hungry},{failed},{},{},{visits},{work},{attacks},{killings},{thefts},{},{william_fail},{william_ask},{william_visits},{close}",
        w.seed,
        ask - initial.0,
        help - initial.1,
        meals[2]
    );
}
fn main() {
    println!(
        "seed,case,carried,turns,meals,unfed,hungry,failed,requests,gifts,visits,work,attacks,killings,thefts,william_meals,william_failed,william_requests,william_visits,near_carrier"
    );
    for seed in 0..100 {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        for case in ["normal", "ration", "private", "uneven", "none"] {
            run(w.clone(), case);
        }
    }
}
