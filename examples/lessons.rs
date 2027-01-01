//! M71. Follow training and distinguish intentions from actual meals.
use village::*;
fn main() {
    println!(
        "seed,case,minute,id,name,event,old,new,mentor,stay,train,coins,loaves,wood,shared_minutes"
    );
    let scene = std::env::args().any(|s| s == "--scene");
    if scene {
        eprintln!(
            "minute,actor,event,target,john_loaves,john_hunger,john_meals,stall,trust_in_margaret"
        );
    }
    for seed in [7, 2, 53, 9, 44, 0, 1, 3, 4, 5] {
        let mut base = World::archived_opening(seed, true);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        base.inhabit("village");
        base.boundary = Some(Box::default());
        base.productive();
        base.livelihoods();
        for case in ["ordinary", "slow"] {
            let mut w = base.clone();
            if case == "slow" {
                w.production
                    .as_mut()
                    .unwrap()
                    .resources
                    .get_mut("woodland")
                    .unwrap()
                    .daily = 5;
            }
            let start = w.clock.now;
            let mut mentors = vec![None; w.people.len()];
            let mut shared = vec![0; w.people.len()];
            let mut last = start;
            let mut meals = 0;
            while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= start + 30 * DAY)
            {
                if last < t {
                    for (k, m) in mentors.iter().enumerate() {
                        if let Some(j) = *m {
                            if w.local(k, j)
                                && w.people[k].activity != "sleep"
                                && w.people[j].activity != "sleep"
                            {
                                shared[k] += t - last;
                            }
                        }
                    }
                    last = t;
                }
                let old = w.people[i].job;
                let cash = w.people[i].coins;
                let ser = w.serial;
                let before = w.output;
                let eaten = w.boundary.as_ref().unwrap().meals;
                let living = w.people[i].health > 0;
                w.step();
                if w.output != before {
                    assert!(living);
                }
                if i == 16 {
                    meals += w.boundary.as_ref().unwrap().meals - eaten;
                }
                for e in w.events.iter().rev().take((w.serial - ser) as usize) {
                    let k = e.actor;
                    let p = &w.people[k];
                    let minute = t - start;
                    if scene
                        && seed == 7
                        && case == "slow"
                        && (25000..28000).contains(&minute)
                        && (k == 16 || e.target == Some(16))
                        && !matches!(
                            e.kind.as_str(),
                            "word of bread" | "misdirection" | "starvation damage"
                        )
                    {
                        let john = &w.people[16];
                        let trust = john
                            .ties
                            .iter()
                            .find(|l| w.people[l.other].name == "Margaret")
                            .map(|l| l.trust);
                        eprintln!(
                            "{minute},{},{},{},{},{},{meals},{},{}",
                            p.name,
                            e.kind,
                            e.target.map(|j| w.people[j].name.as_str()).unwrap_or(""),
                            john.inventory[0],
                            john.hunger,
                            w.stock[0],
                            trust.map(|v| v.to_string()).unwrap_or_default()
                        );
                    }
                    if e.kind == "accepted local apprenticeship" {
                        assert_eq!(k, i);
                        mentors[k] = e.target;
                        shared[k] = 0;
                    } else if e.kind != "training complete" {
                        continue;
                    }
                    let choice = w.living_book().unwrap().diaries[k]
                        .last_choice
                        .as_ref()
                        .unwrap();
                    let j = mentors[k].unwrap();
                    println!(
                        "{seed},{case},{minute},{k},{},{},{},{},{},{},{},{cash},{},{},{}",
                        p.name,
                        e.kind,
                        JOBS[old],
                        JOBS[p.job],
                        w.people[j].name,
                        choice.stay,
                        choice.change,
                        w.stock[0],
                        w.stock[7],
                        shared[k]
                    );
                    if e.kind == "training complete" {
                        mentors[k] = None;
                    }
                }
            }
        }
    }
}
