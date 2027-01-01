//! Follow every settled attempt without relying on the bounded event history.
use village::*;
fn main() {
    println!("case,minute,worker,job,teacher,result,loaves_on_sale");
    for scenario in ["slow", "no_bakers"] {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.boundary = Some(Box::default());
        w.productive();
        w.livelihoods();
        if scenario == "slow" {
            w.production
                .as_mut()
                .unwrap()
                .resources
                .get_mut("woodland")
                .unwrap()
                .daily = 5;
        } else {
            for p in &mut w.people[1..] {
                if p.job == 0 {
                    p.job = 5;
                }
            }
        }
        w.enable_skills(Mode::Combined);
        let start = w.clock.now;
        let mut count = 0;
        while let Some(&(t, _, i)) = w.clock.entries.first().filter(|e| e.0 <= start + 60 * DAY) {
            let before = w.skills().unwrap().students[i].attempts;
            w.step();
            if w.skills().unwrap().students[i].attempts == before {
                continue;
            }
            count += 1;
            let e = w.events.back().unwrap();
            assert_eq!(e.actor, i);
            assert_eq!(e.kind, w.skills().unwrap().students[i].note);
            assert!(w.people[i].health > 0);
            if let Some(j) = e.target {
                assert!(w.local(i, j));
            }
            println!(
                "{scenario},{},{},{},{},{},{}",
                t - start,
                w.people[i].name,
                JOBS[w.people[i].job],
                e.target.map_or("", |j| w.people[j].name.as_str()),
                e.kind,
                w.stock[0]
            );
        }
        assert_eq!(count, w.skills().unwrap().attempts.iter().sum::<u64>());
    }
}
