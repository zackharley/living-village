//! Observe scheduled turns. No interventions, random draws or changes to policy.
use serde::Serialize;
use village::*;
const SPAN: u64 = 30 * DAY;
#[derive(Default, Serialize)]
struct Record {
    seed: u64,
    id: usize,
    job: usize,
    turns: u64,
    requests: i64,
    help: i64,
    reserves: u64,
    paid_market: u64,
    replans: u64,
    #[serde(skip)]
    prior_replans: u64,
    sleep: u64,
    work: u64,
    travel: u64,
    visit: u64,
    waiting: u64,
    other: u64,
    meals: u64,
    recovery_meals: u64,
    misses: u64,
    suppressed: u64,
    empty: u64,
    poor: u64,
    delays: u64,
    longest_fast: u64,
    fast_end: u64,
    longest_stay: u64,
    stay_end: u64,
    #[serde(skip)]
    failures: u64,
    retries: u64,
    max_retries: u64,
    retry_end: u64,
    cash_start: i64,
    cash_end: i64,
    zero_cash: u64,
    high_hunger: u64,
    #[serde(skip)]
    last: u64,
    #[serde(skip)]
    ate: u64,
    #[serde(skip)]
    moved: u64,
    #[serde(skip)]
    streak: u64,
}
impl Record {
    fn interval(&mut self, p: &Person, t: u64) {
        let d = t - self.last;
        self.last = t;
        *match p.activity.as_str() {
            "sleep" => &mut self.sleep,
            "work" | "market labour" => &mut self.work,
            "travel" => &mut self.travel,
            "visit" => &mut self.visit,
            "waiting for bench" | "waiting for work" => &mut self.waiting,
            _ => &mut self.other,
        } += d;
        if p.coins == 0 {
            self.zero_cash += d;
        }
        if p.hunger >= 120 {
            self.high_hunger += d;
        }
        if t - self.ate > self.longest_fast {
            self.longest_fast = t - self.ate;
            self.fast_end = t;
        }
        if t - self.moved > self.longest_stay {
            self.longest_stay = t - self.moved;
            self.stay_end = t;
        }
    }
    fn observe(&mut self, w: &World, t: u64, old: usize, hunger: i32) {
        self.turns += 1;
        let i = self.id;
        let p = &w.people[i];
        if old != p.site {
            self.moved = t;
        }
        let act = p.activity.as_str();
        // A search can buy and consume bread before deciding what to do next.
        // In this engine the two eating paths are the only hunger resets.
        if act == "eat" || p.hunger < hunger {
            if act != "eat" {
                assert_eq!(p.hunger, 0);
                self.recovery_meals += 1;
            }
            self.meals += 1;
            self.ate = t;
            self.failures = 0;
        }
        if act == "packing bread" {
            self.reserves += 1;
        }
        if act == "market labour" {
            self.paid_market += 1;
        }
        if act == "no food" {
            self.misses += 1;
            self.failures += 1;
            if self.failures == 3 {
                self.retries += 1;
            }
            if w.stock[0] == 0 {
                self.empty += 1;
            } else if p.coins < w.price(0) {
                self.poor += 1;
            }
            assert!(
                p.inventory[0] == 0 && (p.site != 0 || w.stock[0] == 0 || p.coins < w.price(0)),
                "available meal missed seed={} id={i} t={t}",
                self.seed
            );
        }
        if act == "work" {
            assert!(
                w.work_block(i).is_none(),
                "blocked work seed={} id={i} t={t}",
                self.seed
            );
        }
        if matches!(act, "waiting for bench" | "waiting for work") {
            self.delays += 1;
            self.streak += 1;
            if self.streak > self.max_retries {
                self.max_retries = self.streak;
                self.retry_end = t;
            }
        } else if act != "gathering materials" {
            self.streak = 0;
        }
    }
}
fn run(seed: u64, physical: bool, trace: Option<usize>) -> Vec<Record> {
    let mut w = if physical {
        World::archived_opening(seed, true)
    } else {
        let mut w = World::new(seed, 50);
        w.advance(180 * DAY + 600);
        w.scenario("control");
        w
    };
    w.advance(0);
    let start = w.clock.now;
    let mut rows: Vec<_> = w
        .people
        .iter()
        .enumerate()
        .map(|(id, p)| Record {
            seed,
            id,
            job: p.job,
            requests: -w.intents.get(&id).map_or(0, |m| m.requests as i64),
            help: -w.intents.get(&id).map_or(0, |m| m.help as i64),
            prior_replans: w.intents.get(&id).map_or(0, |m| m.replans),
            cash_start: p.coins,
            ..Default::default()
        })
        .collect();
    while let Some(&(at, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + SPAN) {
        let t = at - start;
        let old = w.people[i].site;
        let hunger = w.people[i].hunger;
        let decisions = w.people[i].decisions;
        rows[i].interval(&w.people[i], t);
        w.step();
        rows[i].observe(&w, t, old, hunger);
        let p = &w.people[i];
        let decision = p.decisions > decisions;
        // Market stock is audit context, never an input to NPC reasoning.
        if decision
            && p.hunger >= 120
            && p.inventory[0] == 0
            && p.emotions[4] > 82
            && p.goals[1] == 0
            && w.stock[0] > 0
            && p.coins >= w.price(0)
        {
            rows[i].suppressed += 1;
        }
        if trace == Some(i) {
            let p = &w.people[i];
            println!(
                "{}",
                serde_json::json!({"intent":w.intents.get(&i),"decision":decision,"name":p.name,"minute":t,"site":w.places[p.site],"action":p.activity,"coins":p.coins,"before":hunger,"hunger":p.hunger,"stress":p.emotions[4],"fatigue":p.fatigue,"stock":w.stock[0],"price":w.price(0),"bread":p.inventory[0],"holder":w.plane.holder().map(|j|&w.people[j].name),"scores":p.goals,"decisions":p.decisions})
            );
        }
    }
    w.check();
    rows.remove(0);
    for r in &mut rows {
        let p = &w.people[r.id];
        r.interval(p, SPAN);
        r.replans = w.intents.get(&r.id).map_or(0, |m| m.replans) - r.prior_replans;
        if let Some(m) = w.intents.get(&r.id) {
            r.requests += m.requests as i64;
            r.help += m.help as i64;
        }
        r.cash_end = p.coins;
        assert_eq!(
            r.sleep + r.work + r.visit + r.travel + r.waiting + r.other,
            SPAN
        );
    }
    rows
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() == 2 {
        run(
            args[0].parse().unwrap(),
            true,
            Some(args[1].parse().unwrap()),
        );
        return;
    }
    for seed in 0..args.first().map_or(200, |s| s.parse().unwrap()) {
        for physical in [true, false] {
            println!(
                "{}",
                serde_json::to_string(&(physical, run(seed, physical, None))).unwrap()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_meals_split_fast_and_failure_streak() {
        let mut w = World::new(1, 50);
        let mut row = Record {
            id: 1,
            failures: 2,
            ..Default::default()
        };
        w.people[1].activity = "rest".into();
        w.people[1].hunger = 0;
        row.observe(&w, 20, 0, 150);
        row.observe(&w, 25, 0, 0);
        assert_eq!(
            (row.meals, row.recovery_meals, row.ate, row.failures),
            (1, 1, 20, 0)
        );
    }
    #[test]
    fn preparation_preserves_wait_streak_but_a_break_ends_it() {
        let mut w = World::new(1, 50);
        let mut row = Record {
            id: 1,
            ..Default::default()
        };
        for (t, a) in [
            "waiting for bench",
            "gathering materials",
            "waiting for bench",
            "taking a break",
            "waiting for bench",
        ]
        .iter()
        .enumerate()
        {
            w.people[1].activity = a.to_string();
            row.observe(&w, t as u64, 0, 0);
        }
        assert_eq!((row.delays, row.max_retries, row.retry_end), (3, 2, 2));
    }
    #[test]
    fn count_opening_and_trailing_minutes() {
        let w = World::new(1, 50);
        let mut r = Record::default();
        r.interval(&w.people[1], 15);
        r.ate = 15;
        r.interval(&w.people[1], 40);
        assert_eq!((r.longest_fast, r.fast_end, r.longest_stay), (25, 40, 40));
    }
}
