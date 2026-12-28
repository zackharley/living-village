//! Compare paired worlds without adding any knowledge or history to live actors.
use serde::Serialize;
use std::collections::BTreeMap;
use village::*;

const START: u64 = 180 * DAY + 600;
fn outsiders() -> impl Iterator<Item = usize> {
    (1..50).filter(|i| ![2, 3, 5].contains(i))
}

#[derive(Clone, Serialize, PartialEq, Debug)]
struct Turn {
    minute: u64,
    action: String,
    site: Id,
    to: Option<Id>,
    coins: i64,
    hunger: i32,
    bread: i64,
    tools: i64,
    job_open: bool,
}
impl Turn {
    fn read(w: &World, i: Id, before: [i64; 3]) -> Self {
        let p = &w.people[i];
        Self {
            minute: w.clock.now - START,
            action: p.activity.clone(),
            site: p.site,
            to: p.destination,
            coins: p.coins,
            hunger: p.hunger,
            bread: before[0],
            tools: before[1],
            job_open: before[2] != 0,
        }
    }
    fn same(&self, b: &Self) -> bool {
        self.action == b.action && self.site == b.site && self.to == b.to
    }
}
#[derive(Serialize)]
struct PersonTrace {
    id: Id,
    name: String,
    job: String,
    hour: Option<u64>,
    checks: u64,
    first: Option<[Turn; 2]>,
    bread_swaps: [bool; 2],
    tool_swaps: [bool; 2],
    job_swaps: [bool; 2],
    joint_swaps: [bool; 2],
    failed_meals: [usize; 2],
    balance: [i64; 2],
}
type Log = [Vec<Turn>; 50];
fn supply(w: &World) -> [i64; 3] {
    let at = w.clock.entries.first().map_or(w.clock.now, |x| x.0);
    let open = w.treasury > 0
        && w.planning
            .market
            .last_job
            .is_none_or(|(t, _)| t / 360 != at / 360);
    [w.stock[0], w.stock[9], open as i64]
}
fn probe(w: &World, i: Id, good: usize, level: i64, target: &Turn) -> bool {
    if w.stock[good] == level {
        return false;
    }
    let mut fork = w.clone();
    fork.stock[good] = level;
    let before = supply(&fork);
    assert_eq!(fork.clock.entries.first().unwrap().2, i);
    fork.step();
    Turn::read(&fork, i, before).same(target)
}
fn first_change(a: &[Turn], b: &[Turn]) -> Option<[Turn; 2]> {
    // Carry the previous state forward when only one villager takes a turn.
    let (mut j, mut k) = (0, 0);
    while j + 1 < a.len() || k + 1 < b.len() {
        let t = |rows: &[Turn], n: usize| rows.get(n + 1).map_or(u64::MAX, |r| r.minute);
        let next = t(a, j).min(t(b, k));
        while j + 1 < a.len() && a[j + 1].minute == next {
            j += 1
        }
        while k + 1 < b.len() && b[k + 1].minute == next {
            k += 1
        }
        if !a[j].same(&b[k]) {
            return Some([a[j].clone(), b[k].clone()]);
        }
    }
    None
}
fn investigate(
    base: [&World; 2],
    logs: [Log; 2],
    checks: [(Option<u64>, u64); 50],
) -> Vec<PersonTrace> {
    let mut rows: Vec<_> = outsiders()
        .map(|i| {
            let p = &base[0].people[i];
            let [a, b] = [&logs[0][i], &logs[1][i]];
            let first = first_change(a, b);
            assert!(first.is_some() || checks[i].0.is_none());
            PersonTrace {
                id: i,
                name: p.name.clone(),
                job: JOBS[p.job].into(),
                hour: checks[i].0,
                checks: checks[i].1,
                first,
                bread_swaps: [false; 2],
                tool_swaps: [false; 2],
                job_swaps: [false; 2],
                joint_swaps: [false; 2],
                failed_meals: [a, b]
                    .map(|v| v.iter().skip(1).filter(|x| x.action == "no food").count()),
                balance: [a, b].map(|v| v.last().unwrap().coins),
            }
        })
        .collect();
    for (side, start) in base.into_iter().enumerate() {
        let mut w = start.clone();
        let mut pending = BTreeMap::new();
        for (n, row) in rows.iter().enumerate() {
            if let Some([a, b]) = &row.first {
                if a.minute == b.minute {
                    pending.insert((a.minute, row.id), n);
                }
            }
        }
        while !pending.is_empty() {
            let &(t, _, i) = w.clock.entries.first().unwrap();
            if let Some(n) = pending.remove(&(t - START, i)) {
                let row = &mut rows[n];
                let pair = row.first.as_ref().unwrap();
                let other = &pair[1 - side];
                let before = supply(&w);
                row.bread_swaps[side] = probe(&w, i, 0, other.bread, other);
                row.tool_swaps[side] = probe(&w, i, 9, other.tools, other);
                // Change only the vacancy in a disposable copy. No wages move before the turn.
                if pair[side].job_open != other.job_open && w.treasury > 0 {
                    let mut vacancy = w.clone();
                    vacancy.planning.market.last_job =
                        if other.job_open { None } else { Some((t, 0)) };
                    if pair[side].tools != other.tools {
                        row.joint_swaps[side] = probe(&vacancy, i, 9, other.tools, other);
                    }
                    vacancy.step();
                    row.job_swaps[side] = Turn::read(&vacancy, i, before).same(other);
                }
                w.step();
                assert_eq!(Turn::read(&w, i, before), pair[side]);
            } else {
                w.step();
            }
        }
    }
    rows
}
fn main() {
    let mut villages = Vec::new();
    for seed in 0..100 {
        let mut w = World::new(seed, 50);
        w.advance(180 * DAY + 600);
        w.stage_market("credit");
        w.people[3].tie(5).trust = 60;
        let mut z = w.clone();
        z.people[3].tie(5).trust = 59;
        let original = [w.clone(), z.clone()];
        w.advance(10);
        z.advance(10);
        assert!(w.planning.plans[&5].bought == 1 && z.planning.plans[&5].labour == 1);
        let mut studies = vec![];
        let mut traces = vec![];
        for (label, food, tools) in [
            ("normal", 0, 0),
            ("tools", 0, 150),
            ("bread", 150, 0),
            ("both", 150, 150),
            ("bread_floor", 10, 0),
            ("tools_floor", 0, 10),
        ] {
            let [mut a, mut b] = if label == "normal" {
                original.clone()
            } else {
                [w.clone(), z.clone()]
            };
            let mut flags = [0u8; 50];
            let mut checks = [(None, 0); 50];
            let mut logs: [Log; 2] = std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()));
            if label == "normal" {
                for (side, v) in [&a, &b].iter().enumerate() {
                    for i in outsiders() {
                        logs[side][i].push(Turn::read(v, i, supply(v)));
                    }
                }
            }
            for h in 1..=720 {
                for (side, v) in [&mut a, &mut b].into_iter().enumerate() {
                    v.stock[0] = v.stock[0].max(food);
                    v.stock[9] = v.stock[9].max(tools);
                    let end = 180 * DAY + 600 + h * 60;
                    while let Some(&(t, _, i)) = v.clock.entries.first() {
                        if t > end {
                            break;
                        }
                        let before = supply(v);
                        let [x, y, _] = before;
                        v.step();
                        if label == "normal" {
                            logs[side][i].push(Turn::read(v, i, before));
                        }
                        if v.stock[0] < x {
                            flags[i] |= 2
                        }
                        if v.stock[9] < y {
                            flags[i] |= 4
                        }
                    }
                    v.clock.now = end;
                }
                for i in 1..50 {
                    let x = &a.people[i];
                    let y = &b.people[i];
                    if x.site != y.site
                        || x.destination != y.destination
                        || x.activity != y.activity
                    {
                        flags[i] |= 1;
                        checks[i].0.get_or_insert(h);
                        checks[i].1 += 1
                    }
                }
            }
            a.check();
            b.check();
            let n = |mask: u8| {
                (1..50)
                    .filter(|i| ![2, 3, 5].contains(i) && flags[*i] & mask != 0)
                    .count()
            };
            studies.push(serde_json::json!([label, n(1), n(4), n(2)]));
            if label == "normal" {
                traces = investigate([&original[0], &original[1]], logs, checks);
                for row in &mut traces {
                    row.balance = [a.people[row.id].coins, b.people[row.id].coins];
                }
            }
        }
        villages.push(
            serde_json::json!({"seed":seed,"places":w.places,"people":traces,"studies":studies}),
        );
    }
    println!("{}", serde_json::to_string(&villages).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_stock_is_not_itself_a_routine_change() {
        let mut w = World::new(7, 50);
        w.clock.now = START;
        let mut t = Turn::read(&w, 2, [0, 0, 0]);
        let a = t.clone();
        t.bread = 1;
        t.minute += 2;
        assert!(first_change(&[a.clone(), t.clone()], std::slice::from_ref(&a)).is_none());
        t.to = Some(0);
        assert_eq!(
            first_change(&[a.clone(), t.clone()], std::slice::from_ref(&a)),
            Some([t, a])
        );
    }
    #[test]
    fn peter_replay_does_not_alter_the_original() {
        let mut w = World::new(6, 50);
        w.advance(START);
        w.stage_market("credit");
        w.people[3].tie(5).trust = 60;
        while w.clock.entries.first().unwrap().2 != 22
            || w.clock.entries.first().unwrap().0 != START + 852
        {
            assert!(w.clock.entries.first().unwrap().0 <= START + 852);
            w.step();
        }
        let saved = w.hash();
        let mut target = Turn::read(&w, 22, supply(&w));
        target.action = "eat".into();
        target.site = 0;
        target.to = None;
        assert_eq!(w.stock[0], 0);
        assert!(probe(&w, 22, 0, 1, &target));
        assert!(!probe(&w, 22, 9, 4, &target));
        assert_eq!(w.hash(), saved);
        w.step();
        assert_eq!(w.people[22].activity, "no food");
    }
}
