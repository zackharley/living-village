//! Same opening, four matched branches. No counterfactual leaks into play.
use serde::Serialize;
use village::*;
#[derive(Default, Serialize, Debug, PartialEq)]
struct Day {
    response: String,
    will_work: u64,
    will_market: u64,
    will_carpentry: u64,
    will_farm: u64,
    will_end_job: String,
    will_peak_hunger: i32,
    will_failed_meals: u64,
    will_meals: u64,
    will_report: Option<u64>,
    first_report: Option<u64>,
    hungry: usize,
    boards: u64,
    bystanders: usize,
    requests: u64,
    helped: u64,
}
fn day(mut w: World, case: &str) -> Day {
    let start = w.clock.now;
    let output = w.output[1];
    let last = w.reports.len();
    let mut result = Day::default();
    let counts = |w: &World| {
        w.intents
            .values()
            .fold((0, 0), |(a, b), m| (a + m.requests, b + m.help))
    };
    let initial = counts(&w);
    match case {
        "threat" => assert!(w.threaten(0, 1)),
        "witness" | "without" => {
            w.planning.market.disable_safe_wage = case == "without";
            assert!(w.damage(Some(0), 1, 100))
        }
        "calm" => (),
        _ => unreachable!(),
    }
    let actor = if case == "threat" { 1 } else { 2 };
    w.advance(0);
    if case != "calm" {
        let response = w.situations[&actor]
            .response
            .as_ref()
            .expect("immediate reaction");
        assert_eq!(response.at, start);
        result.response = response.choice.clone();
        assert_eq!(w.intents[&actor].need, "Safety");
    }
    let mut cursor = last;
    let mut severe = std::collections::BTreeSet::new();
    while let Some(&(t, _, i)) = w.clock.entries.first().filter(|x| x.0 <= start + DAY) {
        let hunger = w.people[i].hunger;
        w.step();
        let p = &w.people[i];
        if p.activity == "work" || p.activity == "market labour" {
            assert!(
                if p.activity == "market labour" {
                    w.can_labour_here(i)
                } else {
                    w.work_block(i).is_none()
                },
                "blocked shift seed={} actor={i} minute={t} case={case}",
                w.seed
            );
        }
        if i == 2 {
            result.will_peak_hunger = result.will_peak_hunger.max(p.hunger);
            result.will_failed_meals += u64::from(p.activity == "no food");
            result.will_carpentry += u64::from(p.activity == "work" && p.job == 1);
            result.will_farm += u64::from(p.activity == "work" && p.job == 3);
            result.will_market += u64::from(p.activity == "market labour");
            result.will_work += u64::from(p.activity == "work");
            result.will_meals += u64::from(p.activity == "eat" || p.hunger < hunger);
        }
        if p.hunger >= 120 && i >= 2 {
            severe.insert(i);
        }
        for (reporter, victim, _, _) in &w.reports[cursor..] {
            if *victim == 1 {
                result.first_report.get_or_insert(t - start);
                if *reporter == 2 {
                    result.will_report.get_or_insert(t - start);
                }
            }
        }
        cursor = w.reports.len();
    }
    w.check();
    result.will_end_job = JOBS[w.people[2].job].into();
    result.hungry = severe.len();
    result.boards = w.output[1] - output;
    result.bystanders = w.people[2..].iter().filter(|p| p.health < 100).count();
    let final_counts = counts(&w);
    result.requests = final_counts.0 - initial.0;
    result.helped = final_counts.1 - initial.1;
    result
}
fn main() {
    let n = std::env::args().nth(1).map_or(1000, |n| n.parse().unwrap());
    for seed in 0..n {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        let results = ["calm", "threat", "witness", "without"].map(|case| day(w.clone(), case));
        println!("{}", serde_json::to_string(&(seed, results)).unwrap());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocked_trade_does_not_block_a_safe_meal() {
        let mut w = World::archived_opening(44, true);
        w.advance(0);
        let without = day(w.clone(), "without");
        let actual = day(w, "witness");
        assert_eq!(without.will_meals, 0);
        assert!(actual.will_market > 0 && actual.will_meals > 0);
        assert_eq!(actual.will_carpentry, 0);
    }
    #[test]
    fn witness_and_threat_preempt_work_and_do_not_modify_control() {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        let a = day(w.clone(), "calm");
        assert!(!day(w.clone(), "threat").response.is_empty());
        let b = day(w.clone(), "witness");
        assert!(!b.response.is_empty());
        assert_eq!(day(w, "calm"), a);
    }
}
