//! First week of finished practice shifts in the low-wood opening.
use village::*;
fn main() {
    let mut w = World::archived_opening(7, true);
    w.advance(0);
    w.begin_survival("ordinary");
    w.enable_justice();
    w.inhabit("village");
    w.boundary = Some(Box::default());
    w.productive();
    w.livelihoods();
    w.production
        .as_mut()
        .unwrap()
        .resources
        .get_mut("woodland")
        .unwrap()
        .daily = 5;
    w.enable_skills(Mode::Combined);
    w.open_bakery();
    let start = w.clock.now;
    println!("minute,id,worker,trade,teacher,result,loaves");
    while let Some(&(t, _, _)) = w.clock.entries.first().filter(|x| x.0 <= start + 7 * DAY) {
        let prev = w.serial;
        w.step();
        for e in w.events.iter().rev().take((w.serial - prev) as usize) {
            if e.kind.contains(" practice · ") {
                let i = e.actor;
                let p = &w.people[i];
                let teacher = e.target.map(|j| w.people[j].name.as_str()).unwrap_or("");
                println!(
                    "{},{i},{},{},{teacher},{},{}",
                    t - start,
                    p.name,
                    JOBS[p.job],
                    e.kind,
                    w.stock[0]
                );
            }
        }
    }
}
