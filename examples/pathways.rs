//! Matched controls plus independent treatments. No simulated character sees these aggregates.
use serde_json::{Value, json};
use village::{town::Policy, *};

fn trial(base: &World, case: &str, arm: &str) -> Value {
    let mut w = base.clone();
    w.start_archived_integrated_town(if case == "town" { 1 } else { 6 });
    let options = match arm {
        "combined" => Policy::combined(),
        "unassisted" => Policy {
            apprentices: false,
            ..Policy::combined()
        },
        "control" | "rotation" | "reserve" | "both" | "stagger" | "meal" | "lessons" => Policy {
            rotate_sales: matches!(arm, "rotation" | "both"),
            extra_reserve: matches!(arm, "reserve" | "both"),
            stagger_search: arm == "stagger",
            meal_break: arm == "meal",
            apprentices: arm == "lessons",
        },
        _ => unreachable!(),
    };
    w.town.as_mut().unwrap().policy = options;
    let start = w.clock.now;
    let (money, goods) = w.accounts();
    let money = money + w.town.as_ref().unwrap().external;
    let mut vacant = 0;
    let mut previous = [(0, 0); 2];
    let mut closed = [0; 2];
    let mut instruction = vec![];
    let mut missed = [0; 50];
    let mut late = 0;
    let mut empty = 0;
    for day in 1..=60 {
        if case == "shock" && day == 11 {
            w.boundary.as_mut().unwrap().buyers[1] = Some(Offer::new(None, 1, DAY, 0, None));
        }
        while let Some(&(_, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + day * DAY) {
            let a = w.town.as_ref().unwrap();
            let old = a.ended;
            let lessons = a.minds[i].lessons;
            for (j, p) in a.properties.iter().enumerate() {
                previous[j] = (p.generation, p.fitted);
            }
            let p = &w.people[i];
            let dangerous = p.activity == "market labour"
                && p.health > 0
                && p.coins >= w.price(0)
                && w.stock[0] > 0;
            let serial = w.serial;
            w.step();
            let a = w.town.as_ref().unwrap();
            if lessons < a.minds[i].lessons {
                let m = &a.minds[i];
                instruction.push([day as usize, i, m.mentor.unwrap(), w.people[i].site]);
            }
            if old != a.ended {
                for (j, p) in a.properties.iter().enumerate() {
                    if previous[j].0 != p.generation {
                        closed[previous[j].1] += 1;
                    }
                }
            }
            if w.people[i].activity == "looking for work" && w.people[i].coins < 3 {
                missed[i] += 1;
            }
            if dangerous
                && w.people[i].health == 0
                && w.events
                    .iter()
                    .rev()
                    .take_while(|e| e.id > serial)
                    .any(|e| e.kind == "starvation damage")
            {
                late += 1;
            }
        }
        w.advance(start + day * DAY - w.clock.now);
        w.check();
        let a = w.town.as_ref().unwrap();
        vacant += usize::from(a.properties[1].company.is_none());
        empty += usize::from(w.stock[0] == 0);
        assert_eq!(a.ended, closed.iter().sum::<u64>());
        let b = w.boundary.as_ref().unwrap();
        let s = w.society.as_ref().unwrap();
        let c = w.production.as_ref().unwrap();
        let (cash, end) = w.accounts();
        assert_eq!(
            cash,
            money + b.receipts.iter().sum::<i64>() - s.imports / 2 * 3 - a.external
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
    }
    let a = w.town.as_ref().unwrap();
    let jobs = |world: &World, i| world.planning.plans.get(&i).map_or(0, |p| p.labour);
    let people: Vec<_> = (1..50)
        .map(|i| {
            let m = &a.minds[i];
            let p = &w.people[i];
            let practice = w.production.as_ref().unwrap().workers[i].practice;
            json!([
                i,
                p.health,
                jobs(&w, i) - jobs(base, i),
                missed[i],
                m.shifts,
                m.lessons,
                m.mentor,
                practice[0],
                practice[1]
            ])
        })
        .collect();
    json!({"case":case,"arm":arm,"closures":closed,"vacant":vacant,"empty":empty,"instruction":instruction,
 "late":late,"breaks":a.breaks,"hires":a.hired,"cross":a.changed_trade,"trained":a.trained,
 "bread":w.output[0]-base.output[0],"boards":w.output[1]-base.output[1],"people":people})
}
fn main() {
    for seed in 0..100 {
        let mut base = World::new(seed, 50);
        let group = |w: &World| {
            let c: Vec<_> = w.people[1..].iter().filter(|p| p.job == 1).collect();
            json!([
                c.len(),
                c.iter().map(|p| p.coins).sum::<i64>(),
                w.people[1..].iter().map(|p| p.coins).sum::<i64>(),
                w.plane.shifts,
                w.plane.missed
            ])
        };
        let birth = group(&base);
        for p in &mut base.people {
            p.remember_duties = true;
        }
        base.advance(90 * DAY);
        let middle = group(&base);
        base.advance(89 * DAY + 600);
        base.enable_field();
        base.advance(DAY);
        base.scenario("control");
        base.body = Some([-7.55, -1.05]);
        base.advance(0);
        base.begin_survival("ordinary");
        base.enable_justice();
        let mut trials = vec![];
        if [53, 7, 2, 9, 44, 0, 1, 3, 4, 5].contains(&seed) {
            for arm in [
                "control",
                "rotation",
                "reserve",
                "both",
                "stagger",
                "meal",
                "lessons",
                "unassisted",
                "combined",
            ] {
                for case in ["town", "premium", "shock"] {
                    trials.push(trial(&base, case, arm));
                }
            }
        }
        println!(
            "{}",
            json!({"seed":seed,"birth":birth,"middle":middle,"start":group(&base),"trials":trials})
        );
    }
}
