use village::*;
fn main() {
    println!(
        "seed,case,minute,worker,name,action,old,new,mentor,stay,train,bridge,coins,stock,wood,delivered,loaves,foresters"
    );
    for (seed, case) in [
        (4, "undiscounted"),
        (4, "combined"),
        (53, "combined"),
        (53, "gift"),
        (2, "poor_original"),
        (2, "hold"),
        (2, "no_cart"),
    ] {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.boundary = Some(Box::default());
        w.productive();
        w.livelihoods();
        w.book_mut().unwrap().discount = case != "undiscounted";
        if case == "gift" {
            w.people[0].coins -= 5;
            w.people[8].coins += 5;
        }
        if seed == 2 {
            let b = w.book_mut().unwrap();
            b.careers = false;
            b.bakery = false;
            w.production
                .as_mut()
                .unwrap()
                .resources
                .get_mut("woodland")
                .unwrap()
                .daily = 5;
        }
        let start = w.clock.now;
        let base = w.output[0];
        let mut first = true;
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= start + 30 * DAY) {
            let minute = t - start;
            let old = w.people[i].job;
            let loaves = w.output[0];
            let wood = w.society.as_ref().unwrap().wood_waiting;
            let stock = w.stock[0];
            let cash = w.people[i].coins;
            if seed == 2 && minute > 25 * DAY && first {
                first = false;
                if case == "hold" {
                    for j in 1..50 {
                        if w.people[j].job == 1 {
                            w.production.as_mut().unwrap().workers[j].next_change = t + 5 * DAY;
                        }
                    }
                }
                if case == "no_cart" {
                    w.book_mut().unwrap().cart_interval = 10 * DAY;
                }
            }
            let ser = w.serial;
            w.step();
            let p = &w.people[i];
            let note = w.living_book().unwrap().diaries[i]
                .last_choice
                .as_ref()
                .filter(|d| d.at == t);
            let action = if p.job != old {
                "changed"
            } else if seed == 2
                && (25 * DAY..26 * DAY).contains(&minute)
                && w.society.as_ref().unwrap().wood_waiting > wood
            {
                "delivery"
            } else if seed == 2 && (25 * DAY..26 * DAY).contains(&minute) && w.output[0] > loaves {
                "baked"
            } else if seed == 53 && i == 8 && note.is_some() {
                "stayed"
            } else if seed == 53
                && i == 8
                && w.events
                    .iter()
                    .rev()
                    .take((w.serial - ser) as usize)
                    .any(|e| e.kind.contains("commissioned"))
            {
                "invested"
            } else if stock > 0 && w.stock[0] == 0 {
                "last_loaf"
            } else {
                continue;
            };
            let data = note.map_or(",,,".to_owned(), |d| {
                format!(
                    "{},{},{},{}",
                    w.people[d.mentor].name, d.stay, d.change, d.bridge
                )
            });
            println!(
                "{seed},{case},{minute},{i},{},{action},{},{},{data},{cash},{},{},{},{},{}",
                p.name,
                JOBS[old],
                JOBS[p.job],
                w.stock[0],
                w.stock[7],
                w.boundary.as_ref().unwrap().ingredients[7]
                    + w.society.as_ref().unwrap().wood_waiting,
                w.output[0] - base,
                w.people[1..]
                    .iter()
                    .filter(|p| p.health > 0 && p.job == 7)
                    .count()
            );
        }
    }
}
