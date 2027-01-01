//! M87. Observe turns without changing any decisions.
use village::*;
fn liquid_relative(w: &World, i: Id) -> bool {
    let families = &w.society.as_ref().unwrap().families;
    let head = |j: Id| match families[j] {
        House::Kin(h) | House::Dependent(h) => h,
        _ => j,
    };
    (1..w.people.len()).any(|j| {
        i != j
            && head(i) == head(j)
            && w.local(i, j)
            && w.people[j].activity != "sleep"
            && w.people[j].coins >= 3 * w.price(0) - w.people[i].coins
    })
}
fn main() {
    println!(
        "seed,stage,person,refusals,delays,other_job,other_practice,hungry_short_turns,alive,day30_till,day60_till,eligible_kin_turns,repeat_refusal,repeat_delay"
    );
    for seed in [7, 2, 53, 9, 44, 0, 1, 3, 4, 5] {
        for stage in [80, 81, 85] {
            let mut w = World::archived_opening(seed, true);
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
            let b = w.bakery_mut();
            b.notices = stage >= 81;
            b.bargain = stage >= 82;
            b.prices = stage >= 83;
            b.lessons = stage >= 84;
            b.households = stage >= 85;
            let start = w.clock.now;
            let mut stats = vec![[0u64; 6]; w.people.len()];
            let mut mid = 0;
            while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + 60 * DAY)
            {
                let b = w.bakery().unwrap();
                if t <= start + 30 * DAY {
                    mid = b.till;
                }
                let (r, d) = (b.refused, b.outbid);
                let serial = w.serial;
                w.step();
                if i == 0 || i >= stats.len() {
                    continue;
                }
                let a = &mut stats[i];
                let b = w.bakery().unwrap();
                a[0] += b.refused - r;
                a[1] += b.outbid - d;
                let p = &w.people[i];
                if a[1] > 0 {
                    if p.job != 1 {
                        a[2] = 1
                    }
                    if w.events
                        .iter()
                        .rev()
                        .take((w.serial - serial) as usize)
                        .any(|e| e.actor == i && e.kind.contains(" practice · "))
                    {
                        a[3] = 1
                    }
                }
                if p.health > 0 && p.hunger >= 80 && p.inventory[0] == 0 && p.coins < w.price(0) {
                    a[4] += 1;
                    a[5] += u64::from(liquid_relative(&w, i));
                }
            }
            for (i, [r, d, j, p, h, kin]) in stats.into_iter().enumerate().skip(1) {
                println!(
                    "{seed},{stage},{},{r},{d},{j},{p},{h},{},{mid},{},{kin},{},{}",
                    w.people[i].name,
                    u8::from(w.people[i].health > 0),
                    w.bakery().unwrap().till,
                    u8::from(r >= 10),
                    u8::from(d >= 10)
                );
            }
        }
    }
}
