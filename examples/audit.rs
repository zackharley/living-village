//! Inspect completed turns without consuming the event log or changing the world.
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use village::*;

#[derive(Default)]
struct Group {
    count: usize,
    scenarios: BTreeMap<String, usize>,
    examples: Vec<Value>,
}

fn violation(w: &World, i: usize) -> Option<&'static str> {
    let p = &w.people[i];
    match p.activity.as_str() {
        "work" if w.work_block(i).is_some() => Some("blocked work"),
        "no food"
            if p.inventory[0] > 0
                || (p.site == 0
                    && p.destination.is_none()
                    && w.stock[0] > 0
                    && p.coins >= w.price(0)) =>
        {
            Some("available meal missed")
        }
        _ => None,
    }
}

#[derive(Default)]
struct Streak {
    activity: String,
    site: usize,
    n: usize,
    turns: VecDeque<Value>,
}
impl Streak {
    fn observe(&mut self, w: &World, i: usize) -> Option<&'static str> {
        let p = &w.people[i];
        if self.activity != p.activity || self.site != p.site {
            self.activity.clone_from(&p.activity);
            self.site = p.site;
            self.turns.clear();
            self.n = 0;
        }
        self.n += 1;
        let kind = match p.activity.as_str() {
            "no food" => "missed meals",
            "waiting for bench" | "waiting for work" => "blocked shifts",
            _ => return None,
        };
        if self.n <= 3 {
            self.turns.push_back(json!({"minute":w.clock.now-180*DAY,"coins":p.coins,"stock":w.stock[0],"price":w.price(0),"hunger":p.hunger,"site":w.places[p.site],"action":p.activity,"plane":w.plane.location,"holder":w.plane.holder().map(|id|&w.people[id].name),"kit_user":w.planning.kit_user,"block":w.work_block(i)}));
        }
        (self.n == 3).then_some(kind)
    }
}

fn main() {
    let mut groups = BTreeMap::<&str, Group>::new();
    let mut turns = 0;
    for seed in 0..100 {
        let mut initial = World::new(seed, 50);
        initial.advance(180 * DAY + 600);
        for case in ["control", "witness", "credit", "empty"] {
            let mut w = initial.clone();
            if case == "empty" {
                w.scenario("control")
            } else if case == "credit" {
                w.stage_market(case)
            } else {
                w.scenario(case)
            }
            let end = w.clock.now + 7 * DAY;
            let mut meals: Vec<_> = (0..50).map(|_| Streak::default()).collect();
            let mut history: Vec<_> = (0..50).map(|_| Streak::default()).collect();
            while let Some(&(_, _, i)) = w.clock.entries.first().filter(|x| x.0 <= end) {
                if case == "empty" {
                    w.stock[0] = 0;
                }
                w.step();
                turns += 1;
                if let Some(rule) = violation(&w, i) {
                    panic!(
                        "{rule} seed={seed} scenario={case} minute={} actor={i}",
                        w.clock.now
                    );
                }
                let meal = matches!(w.people[i].activity.as_str(), "eat" | "no food");
                if meal {
                    history[i] = Streak::default();
                }
                let h = if meal { &mut meals[i] } else { &mut history[i] };
                if let Some(kind) = h.observe(&w, i) {
                    let g = groups.entry(kind).or_default();
                    g.count += 1;
                    *g.scenarios.entry(case.to_string()).or_default() += 1;
                    if g.examples.len() < 3 && !g.examples.iter().any(|e| e["seed"] == seed) {
                        let p = &w.people[i];
                        g.examples.push(json!({"seed":seed,"scenario":case,"id":i,"name":p.name,"job":JOBS[p.job],"turns":h.turns}));
                    }
                }
            }
            w.check();
        }
    }
    let flags:Vec<_>=groups.into_iter().map(|(kind,g)|json!({"kind":kind,"episodes":g.count,"by_scenario":g.scenarios,"examples":g.examples,"omitted":g.count-g.examples.len()})).collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"runs":400,"turns":turns,"flags":flags})).unwrap()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn witness_must_stop() {
        let mut w = World::new(7, 50);
        w.advance(180 * DAY + 600);
        w.scenario("witness");
        w.advance(0);
        assert_eq!(violation(&w, 2), None);
        w.people[2].activity = "work".into();
        assert_eq!(violation(&w, 2), Some("blocked work"));
    }
    #[test]
    fn empty_stall_is_reviewable_once_per_streak() {
        let mut w = World::new(6, 50);
        w.advance(180 * DAY + 600);
        w.place(2, 0);
        w.people[2].inventory[0] = 0;
        w.people[2].coins = 3;
        w.people[2].activity = "no food".into();
        w.stock[0] = 0;
        let mut h = Streak::default();
        assert_eq!(violation(&w, 2), None);
        for n in 1..=5 {
            assert_eq!(h.observe(&w, 2).is_some(), n == 3)
        }
        w.people[2].activity = "visit".into();
        h.observe(&w, 2);
        w.people[2].activity = "no food".into();
        assert!(h.observe(&w, 2).is_none());
        w.stock[0] = 1;
        assert_eq!(violation(&w, 2), Some("available meal missed"));
    }
}
