//! Compare the archived M109 counter with actual continuous game turns.
use serde_json::{Value, json};
use village::*;
fn historical() -> Value {
    let mut w = World::new(53, 50);
    for p in &mut w.people {
        p.remember_duties = true;
    }
    let mut rows = [[0u64; 5]; 50];
    let mut streak = [0; 50];
    let mut records = vec![];
    let mut phases = vec![];
    for end in [90 * DAY, 179 * DAY + 600, 180 * DAY + 600] {
        let (start, failed, used) = (w.clock.now, w.plane.missed, w.plane.shifts);
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= end) {
            let (f, s) = (w.plane.missed, w.plane.shifts);
            let loc = w.plane.location;
            let arrived = w.people[i].destination == Some(1);
            let here = w.people[i].site == 1;
            w.step();
            let row = &mut rows[i];
            if w.plane.missed > f {
                let Location::Using { actor: j } = loc else {
                    panic!("unexplained miss")
                };
                assert_ne!(i, j);
                assert_ne!(arrived, here);
                row[0] += 1;
                row[1] += u64::from(arrived);
                row[2] += u64::from(w.people[i].activity == "waiting for bench");
                streak[i] += 1;
                row[3] = row[3].max(streak[i]);
                if i == 23 && records.len() < 12 {
                    records.push(json!([t, arrived, w.people[j].name]));
                }
            }
            if w.plane.shifts > s {
                row[4] += 1;
                streak[i] = 0;
                if i == 23 && records.len() < 12 {
                    records.push(json!([t, arrived, null]));
                }
            }
        }
        w.advance(end - w.clock.now);
        phases.push(json!([
            start,
            end,
            w.plane.missed - failed,
            w.plane.shifts - used
        ]));
        if end == 179 * DAY + 600 {
            w.enable_field();
        }
    }
    assert_eq!((w.plane.missed, w.plane.shifts), (5219, 616));
    let workers: Vec<_> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r[0] + r[4] > 0)
        .map(|(i, r)| json!([w.people[i].name, r]))
        .collect();
    json!({"workers":workers,"phases":phases,"peter":records})
}
fn trial(seed: u64, bid: u32) -> Value {
    use town::mind::{Plan, options};
    // Frozen M112 setup, before paid public production was retired.
    let mut w = World::new(seed, 50);
    w.enable_field();
    w.place(0, 1);
    w.body = Some([-7.55, -1.05]);
    w.begin_survival("ordinary");
    w.enable_justice();
    w.start_archived_integrated_town(bid);
    w.town.as_mut().unwrap().policy = town::Policy::combined();
    let millers = w.people.iter().skip(1).filter(|a| a.job == 4).count();
    let mut days = vec![];
    let mut decisions = 0;
    let mut conflicts = 0;
    let mut meal_or_shift = None;
    let mut first = vec![];
    let mut failures = 0;
    let mut repeats = 0;
    let mut prior = [false; 50];
    let mut death = vec![];
    for d in 0..=180 {
        let end = d * DAY + 600;
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= end) {
            let alive = w.people[i].health > 0;
            let serial = w.serial;
            let m = &w.town.as_ref().unwrap().minds[i];
            let before = m.decision.map(|p| p.now);
            w.step();
            let m = &w.town.as_ref().unwrap().minds[i];
            let a = &w.people[i];
            if alive && a.health <= 0 {
                let starving = w
                    .events
                    .iter()
                    .rev()
                    .take_while(|e| e.id > serial)
                    .any(|e| e.kind == "starvation damage" && e.actor == i);
                death.push(json!([t, a.name, JOBS[a.job], starving, w.stock[0]]));
            }
            if let Some(p) = m.decision.filter(|p| p.now == t && before != Some(t)) {
                decisions += 1;
                let mut choices = options(p);
                let (choice, reason) = choices.next().unwrap();
                assert_eq!(Some(choice), m.last);
                if meal_or_shift.is_none()
                    && choice == Plan::Eat
                    && options(p).any(|(plan, _)| matches!(plan, Plan::Attend(_)))
                {
                    meal_or_shift = Some(json!([a.name, p]));
                }
                if let Some((_, alternative)) = choices.find(|(plan, _)| *plan != Plan::Home) {
                    conflicts += 1;
                    if first.len() < 4 {
                        first.push(json!([
                            t,
                            a.name,
                            p.hungry,
                            p.fatigue,
                            p.cash,
                            reason,
                            alternative
                        ]));
                    }
                }
                if matches!(choice, Plan::Supply) && a.activity == "waiting for work" {
                    failures += 1;
                    repeats += u64::from(prior[i]);
                    prior[i] = true;
                } else if a.activity == "work" {
                    prior[i] = false;
                }
            }
        }
        w.advance(end - w.clock.now);
        w.check();
        let a = w.town.as_ref().unwrap();
        assert_eq!((w.plane.missed, w.plane.shifts), (0, 0));
        let staff: Vec<_> = a
            .properties
            .iter()
            .map(|p| p.company.as_ref().map(|f| f.staff.len()))
            .collect();
        days.push(json!([
            d,
            49 - death.len(),
            w.stock[0],
            w.output[0],
            w.stock[3],
            w.stock[4],
            w.stock[7],
            a.ended,
            staff
        ]));
    }
    json!({"seed":seed,"meal_or_shift":meal_or_shift,"millers":millers,"flour_made":w.output[4],"bid":bid,"days":days,"decisions":decisions,"conflicts":conflicts,"first":first,"failures":failures,"repeats":repeats,"deaths":death})
}
fn main() {
    let mut runs = vec![];
    for seed in [53, 48, 7, 3, 44, 0, 1, 2, 4, 5, 9] {
        for bid in [1, 6] {
            runs.push(trial(seed, bid));
        }
    }
    println!("{}", json!({"historical":historical(),"runs":runs}));
}
