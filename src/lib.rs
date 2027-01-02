mod services;
pub use services::*;
mod finances;
pub use finances::*;
pub mod economy;
mod enterprise;
pub mod town;
pub use enterprise::*;
mod skills;
pub use skills::*;
mod livelihood;
pub use livelihood::*;
mod production;
pub use production::*;
mod boundary;
pub use boundary::*;
mod community;
mod delegation;
use community::Care;
mod society;
pub use society::*;
mod justice;
pub use justice::*;
mod survival;
pub use survival::*;
mod market;
pub use market::*;
mod recovery;
pub use recovery::*;
mod plane;
pub use plane::*;
mod needs;
mod reserve;
mod situation;
mod solidarity;
pub mod space;
mod strategy;
mod tasks;
pub use needs::Intent;
use serde::{Deserialize, Serialize};
pub use situation::*;
use std::collections::{BTreeSet, VecDeque};
pub type Id = usize;
pub const DAY: u64 = 1440;
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Calendar {
    pub now: u64,
    ticket: u64,
    pub entries: BTreeSet<(u64, u64, Id)>,
}
impl Calendar {
    pub fn add(&mut self, time: u64, i: Id) -> u64 {
        assert!(time >= self.now);
        self.ticket += 1;
        self.entries.insert((time, self.ticket, i));
        self.ticket
    }
    pub fn cancel(&mut self, i: Id) {
        self.entries.retain(|x| x.2 != i)
    }
    pub fn pop(&mut self) -> Option<Id> {
        let (t, _, i) = self.entries.pop_first()?;
        assert!(t >= self.now);
        self.now = t;
        Some(i)
    }
}
pub fn draw(seed: u64, t: u64, i: Id, key: u64) -> u64 {
    let mut x = seed
        .wrapping_add(t.wrapping_mul(0x9e3779b97f4a7c15))
        .wrapping_add((i as u64).wrapping_mul(0xd1b54a32d192ed03))
        .wrapping_add(key.wrapping_mul(0x94d049bb133111eb));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
pub const GOODS: [&str; 12] = [
    "bread", "boards", "iron", "grain", "flour", "ale", "cloth", "wood", "candles", "tools",
    "wool", "fish",
];
pub const JOBS: [&str; 12] = [
    "baker",
    "carpenter",
    "smith",
    "farmer",
    "miller",
    "brewer",
    "weaver",
    "forester",
    "priest",
    "reeve",
    "shepherd",
    "fisher",
];
const SITES: [usize; 12] = [9, 1, 2, 3, 4, 5, 6, 7, 8, 10, 3, 11];
#[derive(Clone, Serialize, Deserialize)]
pub struct Tie {
    pub other: Id,
    pub trust: i32,
    pub affection: i32,
    pub resentment: i32,
    pub obligation: i32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Memory {
    pub victim: Id,
    pub suspect: Option<Id>,
    pub via: String,
    pub source: Id,
    pub confidence: i32,
    pub at: u64,
    pub cause: u64,
    pub significance: i32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Person {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub remember_duties: bool,
    pub name: String,
    pub age: u8,
    pub home: Id,
    pub site: Id,
    pub destination: Option<Id>,
    pub health: i32,
    pub injuries: i32,
    pub hunger: i32,
    pub fatigue: i32,
    pub job: Id,
    pub employer: Option<Id>,
    pub coins: i64,
    pub debt: i64,
    pub inventory: [u32; 12],
    pub traits: [i32; 11],
    pub emotions: [i32; 6],
    pub ties: Vec<Tie>,
    pub beliefs: VecDeque<Memory>,
    pub goals: [i32; 6],
    pub plan: usize,
    pub activity: String,
    pub decisions: u64,
    pub last: u64,
    pub streak: u64,
    pub longest: u64,
}
impl Person {
    pub fn tie(&mut self, j: Id) -> &mut Tie {
        if let Some(k) = self.ties.iter().position(|x| x.other == j) {
            return &mut self.ties[k];
        }
        if self.ties.len() >= 24 {
            // Prefer the oldest uncommitted acquaintance. Historical studies
            // keep their original insertion-order eviction.
            let forget = if self.remember_duties {
                self.ties
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, link)| link.obligation)
                    .unwrap()
                    .0
            } else {
                0
            };
            self.ties.remove(forget);
        }
        self.ties.push(Tie {
            other: j,
            trust: 40,
            affection: 0,
            resentment: 0,
            obligation: 0,
        });
        self.ties.last_mut().unwrap()
    }
    pub fn trust(&self, j: Id) -> i32 {
        self.ties
            .iter()
            .find(|x| x.other == j)
            .map_or(40, |x| x.trust)
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub at: u64,
    pub actor: Id,
    pub target: Option<Id>,
    pub site: Id,
    pub kind: String,
    pub parents: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<Box<Response>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<String>,
    #[serde(default)]
    pub intimidation: i32,
    pub scores: Option<[i32; 6]>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Body {
    pub victim: Id,
    pub site: Id,
    pub cause: u64,
    pub hidden: bool,
    pub blood: bool,
    pub cleared: bool,
    pub found_at: Option<u64>,
    pub evidence: Option<Id>,
    pub heir: Option<Id>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct World {
    #[serde(default, skip_serializing_if = "economy::Ledger::inactive")]
    pub ledger: economy::Ledger,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finances: Option<Finances>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub services: Option<LocalServices>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub town: Option<Box<town::Town>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub society: Option<Society>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justice: Option<Justice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scarcity: Option<Scarcity>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub intents: std::collections::BTreeMap<Id, Intent>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub needs_at: std::collections::BTreeMap<Id, u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop_point: Option<[f64; 2]>,
    #[serde(default)]
    pub plane: Plane,
    #[serde(default)]
    pub planning: Planning,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub door_closed: bool,
    pub seed: u64,
    pub clock: Calendar,
    pub people: Vec<Person>,
    pub places: Vec<String>,
    pub roads: Vec<u64>,
    pub present: Vec<Vec<Id>>,
    pub owners: Vec<Id>,
    pub stock: [i64; 12],
    pub treasury: i64,
    pub export_income: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boundary: Option<Box<Boundary>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub production: Option<Box<Production>>,
    pub output: [u64; 12],
    pub events: VecDeque<Event>,
    pub serial: u64,
    pub bodies: Vec<Body>,
    pub reports: Vec<(Id, Id, Option<Id>, u64)>,
    pub steps: u64,
    pub situations: std::collections::BTreeMap<Id, Situation>,
}
impl World {
    pub fn new(seed: u64, n: usize) -> Self {
        assert!(n >= 4);
        let houses = (n * 3 / 10).max(1);
        let mut places: Vec<_> = [
            "Market", "Workshop", "Forge", "Fields", "Mill", "Tavern", "Loom", "Forest", "Chapel",
            "Bakery", "Hall", "River", "Granary", "Stables", "Inn",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        places.extend((0..houses).map(|x| format!("Cottage {}", x + 1)));
        let mut w = Self {
            ledger: Default::default(),
            finances: None,
            services: None,
            intents: Default::default(),
            scarcity: None,
            justice: None,
            town: None,
            society: None,
            needs_at: Default::default(),
            body: None,
            drop_point: None,
            seed,
            clock: Calendar::default(),
            roads: (0..places.len())
                .map(|i| {
                    if i == 0 {
                        0
                    } else {
                        4 + draw(seed, 0, i, 50) % 22
                    }
                })
                .collect(),
            present: vec![vec![]; places.len()],
            places,
            owners: (0..houses).map(|i| i + 1).collect(),
            people: vec![],
            stock: [n as i64 * 3; 12],
            treasury: n as i64 * 80,
            export_income: 0,
            boundary: None,
            production: None,
            output: [0; 12],
            events: VecDeque::new(),
            serial: 0,
            bodies: vec![],
            reports: vec![],
            steps: 0,
            situations: Default::default(),
            door_closed: false,
            plane: Plane::default(),
            planning: Planning::default(),
        };
        for i in 0..n {
            let r = |k| draw(seed, 0, i, k);
            let home = 15 + (i + houses - 1) % houses;
            let job = match i {
                1 | 2 => 1,
                3 => 9,
                4 => 0,
                _ => (r(1) % 12) as usize,
            };
            let name = match i {
                0 => "Player".into(),
                1 => "Thomas".into(),
                2 => "William".into(),
                3 => "Margaret".into(),
                _ => format!(
                    "{} {}",
                    [
                        "Edith", "Alan", "Agnes", "John", "Rose", "Peter", "Matilda", "Hugh"
                    ][r(2) as usize % 8],
                    i
                ),
            };
            let mut p = Person {
                remember_duties: false,
                name,
                age: 16 + (r(3) % 52) as u8,
                home,
                site: home,
                destination: None,
                health: 100,
                injuries: 0,
                hunger: 10,
                fatigue: 0,
                job,
                employer: (i == 2).then_some(1),
                coins: 5 + (r(4) % 30) as i64,
                debt: (r(5) % 18) as i64,
                inventory: [2; 12],
                traits: std::array::from_fn(|k| (r(10 + k as u64) % 101) as i32),
                emotions: [0, 0, 0, 50, 0, 0],
                ties: vec![],
                beliefs: VecDeque::new(),
                goals: [0; 6],
                plan: 0,
                activity: "sleep".into(),
                decisions: 0,
                last: 0,
                streak: 0,
                longest: 0,
            };
            for k in 0..5 {
                let j = (r(30 + k) % n as u64) as usize;
                if i != j {
                    let tie = p.tie(j);
                    tie.trust = (r(40 + k) % 101) as i32;
                    tie.affection = tie.trust - 50;
                    tie.resentment = (-tie.affection).max(0)
                }
            }
            for j in (home - 15 + 1..n).step_by(houses).take(6) {
                if i != j {
                    let t = p.tie(j);
                    t.obligation = 80;
                    t.affection = 60;
                    t.trust = 70
                }
            }
            if i == 2 {
                p.tie(1).obligation = 90
            }
            w.people.push(p);
            w.present[home].push(i);
            if i != 0 {
                w.clock.add(300 + r(7) % 120, i);
            }
        }
        w
    }
    pub fn place(&mut self, i: Id, s: Id) {
        self.finish_plane(i);
        let p = &mut self.people[i];
        self.present[p.site].retain(|&j| j != i);
        self.present[s].push(i);
        p.site = s;
        p.destination = None;
    }
    pub fn local(&self, i: Id, j: Id) -> bool {
        if self.body.is_some() && (i == 0 || j == 0) && !self.near_person(i.max(j)) {
            return false;
        }
        let a = &self.people[i];
        let b = &self.people[j];
        a.site == b.site
            && self.sight_line(i, j)
            && a.destination.is_none()
            && b.destination.is_none()
            && a.health > 0
            && b.health > 0
    }
    pub fn record(&mut self, i: Id, j: Option<Id>, kind: &str, parents: &[u64]) -> u64 {
        self.serial += 1;
        if self.events.len() == 2048 {
            self.events.pop_front();
        }
        self.events.push_back(Event {
            id: self.serial,
            at: self.clock.now,
            actor: i,
            target: j,
            site: self.people[i].site,
            kind: kind.into(),
            parents: parents.iter().copied().filter(|&x| x != 0).collect(),
            scores: None,
            response: None,
            blocked: None,
            intimidation: 0,
        });
        let id = self.serial;
        if matches!(kind, "attack" | "threat" | "theft") {
            if let Some(v) = j {
                self.witness(id, i, v, kind);
            }
        }
        id
    }
    pub fn travel(&mut self, i: Id, s: Id) -> u64 {
        self.finish_plane(i);
        let cost = self.trip_minutes(i, s);
        let p = &mut self.people[i];
        p.destination = Some(s);
        "travel".clone_into(&mut p.activity);
        cost
    }
    pub fn check(&self) {
        if let Some(s) = &self.services {
            s.check(self);
        }
        self.check_plane();
        if let Some(c) = &self.production {
            assert_eq!(c.workers.len(), self.people.len());
            assert!(c.planes.len() <= self.people.len());
            assert_eq!(
                c.plane_shifts + c.planes.iter().map(|t| u64::from(t.remaining)).sum::<u64>(),
                24 * (c.planes.len() as u64 + c.repairs)
            );
            for t in &c.planes {
                assert!(
                    t.remaining <= 24
                        && t.owner < self.people.len()
                        && t.partner
                            .is_none_or(|p| p != t.owner && p < self.people.len())
                );
                if let Some(user) = t.user {
                    assert!(self.at_bench(user) && (user == t.owner || t.partner == Some(user)));
                }
            }
        }
        for (&i, &(j, cause)) in &self.planning.market.advances {
            assert!(
                i != j
                    && cause <= self.serial
                    && self.people[i].health > 0
                    && self.people[j].health > 0
            );
        }
        assert!(
            self.planning
                .market
                .wear
                .values()
                .all(|&v| v <= HAMMER_LIFE)
        );
        let mut count = vec![0; self.people.len()];
        for (s, v) in self.present.iter().enumerate() {
            for &i in v {
                assert_eq!(self.people[i].site, s);
                count[i] += 1
            }
        }
        let mut pending = vec![0; count.len()];
        for &(t, _, i) in &self.clock.entries {
            assert!(t >= self.clock.now);
            pending[i] += 1
        }
        for (i, p) in self.people.iter().enumerate() {
            assert_eq!(count[i], 1);
            assert_eq!(pending[i], usize::from(i != 0 && p.health > 0));
            assert!(p.coins >= 0);
            for m in &p.beliefs {
                assert!(m.cause > 0 && m.cause <= self.serial && m.at <= self.clock.now)
            }
        }
        assert!(self.treasury >= 0);
        assert!(self.stock.iter().all(|x| *x >= 0));
    }
}
impl World {
    pub fn learn(
        &mut self,
        i: Id,
        v: Id,
        s: Option<Id>,
        via: &str,
        source: Id,
        confidence: i32,
        parent: u64,
    ) {
        if self.people[i].health == 0 {
            return;
        }
        if self.people[i].beliefs.iter().any(|m| {
            m.victim == v
                && m.suspect == s
                && m.confidence >= confidence
                && (via != "body" || m.via == "body")
        }) {
            return;
        }
        let cause = self.record(
            i,
            Some(source),
            &format!("{via} about #{v}, suspect {s:?}, confidence {confidence}"),
            &[parent],
        );
        let p = &mut self.people[i];
        let significance = p.traits[2] / 3
            + p.ties
                .iter()
                .find(|x| x.other == v)
                .map_or(0, |x| x.affection.max(0) + x.obligation / 3);
        p.emotions[2] = p.emotions[2].max(significance);
        p.emotions[0] = p.emotions[0].max(confidence / 2);
        if let Some(j) = s {
            if j != i {
                let t = p.tie(j);
                t.trust = (t.trust - confidence / 2).max(0);
                t.resentment = (t.resentment + confidence / 2).min(100);
                p.emotions[1] = significance;
            }
        }
        if p.beliefs.len() == 16 {
            p.beliefs.pop_front();
        }
        p.beliefs.push_back(Memory {
            victim: v,
            suspect: s,
            source,
            via: via.into(),
            confidence,
            at: self.clock.now,
            cause,
            significance,
        })
    }
    pub fn tell(&mut self, i: Id, j: Id, lie: Option<Id>) -> bool {
        if !self.local(i, j) || i == j {
            return false;
        }
        let Some(m) = self.people[i]
            .beliefs
            .iter()
            .max_by_key(|m| m.confidence)
            .cloned()
        else {
            return false;
        };
        let trust = self.people[j].trust(i);
        if trust < 10 {
            return false;
        }
        let s = lie.or(m.suspect);
        let c = ((m.confidence + trust) / 2 - 8).clamp(1, 95);
        self.learn(
            j,
            m.victim,
            s,
            if lie.is_some() {
                "deception"
            } else {
                "testimony"
            },
            i,
            c,
            m.cause,
        );
        true
    }
    pub fn report(&mut self, i: Id) -> bool {
        if self.people[i].site != 10 || self.people[i].health == 0 {
            return false;
        }
        let Some(m) = self.people[i]
            .beliefs
            .iter()
            .max_by_key(|m| m.confidence)
            .cloned()
        else {
            return false;
        };
        if self
            .reports
            .iter()
            .any(|x| x.0 == i && x.1 == m.victim && x.2 == m.suspect)
        {
            return false;
        }
        let id = self.record(i, m.suspect, "report", &[m.cause, self.people[i].last]);
        if self.reports.len() >= 2048 {
            self.reports.remove(0);
        }
        self.reports.push((i, m.victim, m.suspect, id));
        true
    }
}
pub const ACTIONS: [&str; 6] = ["sleep", "eat", "work", "visit", "report", "seek"];
impl Person {
    pub fn evaluate(&self, h: u64, reported: bool, noise: i32) -> [i32; 6] {
        let m = self.beliefs.iter().max_by_key(|x| x.confidence);
        let [
            honest,
            brave,
            empathy,
            aggression,
            curious,
            loyal,
            ambition,
            greed,
            risk,
            social,
            faith,
        ] = self.traits;
        let [fear, anger, grief, _, stress, guilt] = self.emotions;
        let duty = m.map_or(0, |x| x.significance + loyal / 4);
        [
            self.fatigue + if !(6..22).contains(&h) { 180 } else { 0 },
            if stress > 82 && self.inventory[0] == 0 {
                0
            } else {
                self.hunger * 2 + stress / 5
            },
            if (7..17).contains(&h) {
                115 + ambition / 3 + greed / 5 + (self.debt > 0) as i32 * 20 - grief / 2
            } else {
                5
            },
            social / 2 + noise + if (17..22).contains(&h) { 65 } else { 0 },
            m.filter(|_| !reported).map_or(-500, |x| {
                x.confidence + brave / 2 + honest / 3 + faith / 4 + duty / 3 - fear - guilt - 35
            }),
            m.map_or(-500, |x| {
                if x.suspect.is_some() {
                    aggression + anger + risk / 3 - fear - 55
                } else {
                    curious + empathy / 4 + grief / 2 - 25
                }
            }),
        ]
    }
}
impl World {
    pub fn advance(&mut self, minutes: u64) {
        let end = self.clock.now + minutes;
        while self.clock.entries.first().is_some_and(|x| x.0 <= end) {
            self.step();
        }
        self.clock.now = end
    }
    pub fn step(&mut self) -> bool {
        let Some(i) = self.clock.pop() else {
            return false;
        };
        self.review_firms();
        self.collect_pay(i);
        self.finish_plane(i);
        self.steps += 1;
        let t = self.clock.now;
        let r = |k| draw(self.seed, t, i, k);
        let noise = (r(61) % 36) as i32;
        let field = self.body.is_some();
        let delay = if field {
            52 + r(62) % 31
        } else {
            155 + r(62) % 55
        };
        if field {
            if self.fast(i) {
                return true;
            }
            self.update_needs(i);
            self.service_tick(i);
        }
        let arrived = self.people[i].destination;
        if let Some(s) = arrived {
            self.place(i, s);
            self.notice_arrival(i);
        }
        let escaped = self
            .situations
            .get_mut(&i)
            .is_some_and(|s| std::mem::take(&mut s.escape));
        self.observe(i);
        if arrived.is_some()
            && !self.situations.get(&i).is_some_and(|s| s.pending.is_some())
            && self
                .situations
                .get(&i)
                .is_some_and(|s| s.listener.is_some())
        {
            if let Some(listener) = self.situations.get_mut(&i).and_then(|s| s.listener.take()) {
                if self.local(i, listener) {
                    let m = self.people[i].beliefs.back().unwrap().clone();
                    let confidence = (m.confidence + self.people[listener].trust(i)) / 2 - 10;
                    self.learn(
                        listener,
                        m.victim,
                        m.suspect,
                        "testimony",
                        i,
                        confidence,
                        m.cause,
                    );
                }
            }
            self.people[i].activity = "visit".into();
            let delay = if field { self.task_delay(i) } else { delay };
            self.clock.add(t + delay, i);
            return true;
        }
        if self.react(i) || self.regroup(i) {
            if field {
                self.intents.entry(i).or_default().seeking = false;
                self.intents.entry(i).or_default().explain(
                    t,
                    "Safety",
                    "Immediate",
                    "Respond to danger",
                    &self.people[i].activity,
                    "A local emergency",
                    "When safe",
                );
            }
            return true;
        }
        if field {
            if self.deliver(i) || self.aftercare(i) {
                return true;
            }
            let integrated = self.town.as_ref().is_some_and(|a| a.community);
            if self.town.is_some() {
                self.settle_town(i);
                if !integrated {
                    self.town_turn(i);
                    return true;
                }
                self.intents.entry(i).or_default();
            }
            if self.skill_turn(i) {
                return true;
            }
            self.community(i);
            self.household(i);
            if self.complain(i) {
                return true;
            }
            if self.pursue_food(i) {
                return true;
            }
            self.ask_food(i);
            if integrated {
                self.town_turn(i);
                return true;
            }
            self.adapt(i);
            if self.seek_shift(i) {
                return true;
            }
        }
        let interrupt = field
            && self
                .intents
                .entry(i)
                .or_default()
                .interrupt(&self.people[i], t);
        if interrupt {
            self.stop_search(i, "Urgent need");
        }
        if field && self.resolve_bid(i, interrupt) {
            return true;
        }
        if !interrupt && self.continue_search(i, delay) {
            return true;
        }
        if field && !interrupt && self.seek_safe_wage(i) {
            return true;
        }
        let blocked = self.work_block(i);
        let task = self.people[i].activity.as_str();
        let completing = field
            && !interrupt
            && matches!(
                task,
                "preparing meal" | "gathering materials" | "looking for company"
            );
        if field
            && !interrupt
            && arrived.is_none()
            && !escaped
            && blocked.is_none()
            && matches!(task, "work" | "market labour")
        {
            self.schedule_task(i, "taking a break", 5 + draw(self.seed, t, i, 505) % 7);
            return true;
        }
        let mut changed = false;
        if let Some(state) = self.situations.get_mut(&i) {
            changed = state.work_reason.as_deref() != blocked;
            if changed {
                state.work_reason = blocked.map(str::to_owned);
            }
        }
        let intimidation = self
            .situations
            .get(&i)
            .and_then(|state| state.threat)
            .filter(|&(_, end)| end > t)
            .map(|(_, end)| ((end - t) as i32 * (100 - self.people[i].traits[8]) / DAY as i32))
            .unwrap_or(0);
        let p = &mut self.people[i];
        if interrupt
            || (arrived.is_none() && !completing)
            || escaped
            || (p.plan == 2 && blocked.is_some())
        {
            p.beliefs
                .retain(|m| t - m.at < DAY * (7 + m.confidence as u64));
            if !field && !escaped && arrived.is_none() {
                p.hunger = (p.hunger + 18).min(150);
                p.fatigue = (p.fatigue + 14).min(150);
                for x in &mut p.emotions {
                    *x = (*x - 2).max(0)
                }
            }
            let m = p.beliefs.iter().max_by_key(|x| x.confidence);
            let reported = m.is_some_and(|m| {
                self.reports
                    .iter()
                    .any(|x| x.0 == i && x.1 == m.victim && x.2 == m.suspect)
            });
            let cause = m.map_or(0, |x| x.cause);
            p.goals = p.evaluate(t % DAY / 60, reported, noise);
            p.goals[4] -= intimidation;
            let a = if field {
                self.intents
                    .entry(i)
                    .or_default()
                    .choose(p, t, blocked.is_some())
            } else {
                (0..6)
                    .filter(|&a| a != 2 || blocked.is_none())
                    .max_by_key(|&k| p.goals[k])
                    .unwrap()
            };
            p.streak = if p.plan == a { p.streak + 1 } else { 1 };
            p.longest = p.longest.max(p.streak);
            p.plan = a;
            p.decisions += 1;
            let s = match a {
                0 => p.home,
                1 => {
                    if p.inventory[0] > 0 {
                        p.site
                    } else {
                        0
                    }
                }
                2 => SITES[p.job],
                3 => {
                    if noise < 15 {
                        5
                    } else {
                        0
                    }
                }
                4 => 10,
                _ => {
                    if p.job == 9 {
                        10
                    } else {
                        0
                    }
                }
            };
            if changed || intimidation > 0 || a >= 4 || (cause != 0 && p.last == 0) {
                let last = p.last;
                let e = self.record(
                    i,
                    None,
                    ACTIONS[a],
                    &[cause, if changed || intimidation > 0 { last } else { 0 }],
                );
                self.events.back_mut().unwrap().scores = Some(self.people[i].goals);
                self.events.back_mut().unwrap().intimidation = intimidation;
                self.events.back_mut().unwrap().blocked = blocked.map(str::to_owned);
                self.people[i].last = e;
            }
            if self.people[i].site != s {
                let d = self.travel(i, s);
                self.clock.add(t + d, i);
                return true;
            }
        }
        let a = self.people[i].plan;
        if field
            && a == 1
            && self.intents.get(&i).is_some_and(|m| m.provision)
            && self.people[i].site == 0
            && self.people[i].hunger < 95
        {
            self.reserve(i);
            return true;
        }
        if field && !completing && self.prepare(i, a) {
            return true;
        }
        ACTIONS[a].clone_into(&mut self.people[i].activity);
        match a {
            0 => {
                if !field {
                    self.people[i].fatigue = 0
                }
            }
            1 => {
                if self.people[i].inventory[0] == 0 {
                    if field && self.people[i].site == 0 {
                        let price = self.price(0);
                        let mind = self.intents.entry(i).or_default();
                        mind.price = price;
                        mind.quoted = t;
                        mind.retry_food = if self.stock[0] == 0 { t + 60 } else { t };
                    }
                    self.buy(i, 0);
                }
                let p = &mut self.people[i];
                if p.inventory[0] > 0 {
                    p.inventory[0] -= 1;
                    if let Some(b) = &mut self.boundary {
                        b.meals += 1;
                    }
                    self.people[i].hunger = 0;
                    self.seen_loaf(i);
                } else {
                    p.emotions[4] = 90;
                    "no food".clone_into(&mut p.activity);
                }
            }
            2 => {
                if !self.work(i) {
                    if self.seek_hammer(i) {
                        return true;
                    }
                    if self.start_search(i) {
                        return true;
                    }
                    if field && self.delay_shift(i) {
                        return true;
                    }
                    self.people[i].activity = if self.people[i].job == 1 {
                        "waiting for bench"
                    } else {
                        "waiting for work"
                    }
                    .into();
                }
            }
            4 => {
                self.report(i);
            }
            _ => self.social(i),
        }
        // A fatal confrontation can interrupt its own actor. That interrupt
        // already replaced the ordinary follow-up with an immediate ticket.
        let pending = self.situations.get(&i).is_some_and(|s| s.pending.is_some());
        if self.people[i].health > 0 && !pending {
            let delay = if field { self.task_delay(i) } else { delay };
            self.clock.add(t + delay, i);
        }
        true
    }
    fn social(&mut self, i: Id) {
        let site = self.people[i].site;
        let v = &self.present[site];
        let r = draw(self.seed, self.clock.now, i, 66);
        let Some(j) = (0..v.len().min(8))
            .map(|k| v[(r as usize % v.len() + k) % v.len()])
            .find(|&j| j != i && self.local(i, j))
        else {
            return;
        };
        if j != 0
            && self.people[i].plan == 5
            && self.people[i]
                .beliefs
                .iter()
                .any(|m| m.suspect == Some(j) && m.confidence > 65)
            && self.people[i].traits[3] + self.people[i].emotions[1] > 120
        {
            self.damage(Some(i), j, 25);
            return;
        }
        if let Some(c) = self.avoid(i, j) {
            self.record(i, Some(j), "avoided conversation", &[c]);
            return;
        }
        self.pass_word(i, j);
        let p = &mut self.people[i];

        let trait0 = p.traits[0];
        let t = p.tie(j);
        t.trust = (t.trust + 1).min(95);
        t.affection = (t.affection + 1).min(100);
        p.emotions[3] = 60;
        let lie = if trait0 < 20 {
            p.ties
                .iter()
                .max_by_key(|x| x.resentment)
                .filter(|x| x.resentment > 25)
                .map(|x| x.other)
        } else {
            None
        };
        self.tell(i, j, lie);
        if j != 0 {
            self.tell(j, i, None);
        }
    }
    pub fn price(&self, g: Id) -> i64 {
        let premium = if g == 0 {
            self.living_book().map_or(0, |b| b.premium.max(0))
        } else {
            0
        };
        premium
            + if self.stock[g] < self.people.len() as i64 {
                3
            } else {
                1
            }
    }
    pub fn buy(&mut self, i: Id, g: Id) -> bool {
        let mut town = self.town.take();
        let result = self.buy_at(i, g, town.as_deref_mut());
        self.town = town;
        result
    }
    fn buy_at(&mut self, i: Id, g: Id, town: Option<&mut town::Town>) -> bool {
        if i >= self.people.len() || g >= GOODS.len() {
            return false;
        }
        let price = self.price(g);
        let home = if g == 0 { self.member_home(i) } else { None };
        let available = self.people[i].coins.saturating_add(if home.is_some() {
            self.food_funds(i)
        } else {
            0
        });
        let p = &self.people[i];
        if g == 0 && p.health > 0 && p.site == 0 && p.destination.is_none() {
            if let Some(f) = &mut self.finances {
                f.price[i] = price;
            }
            self.market_visit(price, available, self.stock[0]);
        }
        let p = &mut self.people[i];
        if p.health == 0
            || p.site != 0
            || p.destination.is_some()
            || available < price
            || self.stock[g] == 0
        {
            return false;
        }
        let legacy = town.is_none();
        if !town::Town::checkout(
            town,
            &mut self.ledger,
            self.clock.now,
            &mut self.treasury,
            &mut self.stock[g],
            economy::Entity::Resident(i),
            home.map(|h| (h, self.finances.as_mut().unwrap().account(h))),
            &mut p.coins,
            &mut p.inventory[g],
            g,
            price,
        ) {
            return false;
        }
        if legacy {
            self.firm_sale(g, price);
        }
        if g == 0 {
            self.seen_loaf(i);
        }
        true
    }
    pub fn work(&mut self, i: Id) -> bool {
        if self
            .town
            .as_ref()
            .is_some_and(|a| a.defined_industries() || self.people[i].job < 2)
        {
            return false;
        }
        if self
            .society
            .as_ref()
            .is_some_and(|s| s.training[i].is_some())
        {
            return false;
        }
        if self.work_block(i).is_some() {
            return false;
        }
        let limit = self.people.len() as i64 * 10;
        let employer = self.people[i]
            .employer
            .filter(|&j| self.people[j].health > 0);
        let p = &mut self.people[i];
        let job = p.job;
        if self.treasury < 2 || p.health == 0 || p.destination.is_some() || p.site != SITES[job] {
            return false;
        }
        if job == 1
            && self
                .production
                .as_ref()
                .is_some_and(|c| c.planes.iter().any(|t| t.user == Some(i)))
        {
            return false;
        }
        if !self.ready_recipe(i) {
            return self.alternative(i);
        }
        if job == 2 && !self.hammer_ready(i) {
            return false;
        }
        if job == 1 && self.needs_cleaning(1) {
            return false;
        }
        if job == 1 && !self.extra_plane(i) {
            let busy = self.planning.kit_user.is_some()
                || matches!(self.plane.location, Location::Using { .. });
            let kit = self.at_bench(i) && self.planning.plans.get(&i).is_some_and(|p| p.kits > 0);
            if !busy && !self.can_take_plane(i) && self.plane.holder() != Some(i) && kit {
                self.planning.kit_user = Some(i);
                if let Some(b) = &mut self.boundary {
                    b.tools_used += 1;
                }
                self.planning.plans.get_mut(&i).unwrap().kits -= 1;
            } else if busy || !self.start_plane(i) {
                self.plane.missed += 1;
                return self.alternative(i);
            }
            self.plane.shifts += 1;
        }
        let before = self.people[i].coins;
        let wage = if job == 0 && self.living_book().is_some_and(|b| b.bakery) {
            let Some(rate) = self.bread_bid(i) else {
                return self.alternative(i);
            };
            rate
        } else {
            2
        };
        if job == 0 && !self.room_for_baker(wage) {
            return self.alternative(i);
        }
        if !self.inputs(job) {
            if self.living_book().is_some_and(|b| b.careers) {
                if job == 0 {
                    self.book_mut().unwrap().inputs_missing += 1;
                }
                return self.alternative(i);
            }
            return false;
        }
        let p = &mut self.people[i];
        let amount = if job == 0 {
            14
        } else if self.society.is_some() && matches!(job, 3 | 4 | 7) {
            5
        } else {
            2
        };
        if let Some(m) = self.intents.get_mut(&i) {
            m.failures = 0;
        }
        let amount = amount
            + u64::from(
                matches!(job, 1 | 2 | 3 | 4)
                    && p.inventory[9] > 0
                    && self
                        .society
                        .as_ref()
                        .is_some_and(|s| s.debts[i].is_some_and(|d| d.tool && !d.overdue)),
            );
        let timber = if job == 1 && self.enterprise(1).is_some() {
            self.timber_price(1).unwrap()
        } else {
            0
        };
        let amount = self.practice(i, job, amount);
        self.output[job] += amount;
        // Outside merchants buy one unit per shift and any overflow at one coin.
        let produced = self.stock[job] + amount as i64;
        // Offer only this batch. Previously rejected goods remain in stock.
        let offer = (produced - limit).max(1);
        let (sold, paid) = self.boundary.as_mut().map_or((offer, offer), |b| {
            b.sell(job, self.clock.now, offer.min(amount as i64))
        });
        self.stock[job] = produced - sold;
        if job == 0 {
            if let Some(b) = self.book_mut() {
                b.replenishment = (b.replenishment - (amount as i64 - sold)).max(0);
            }
        }
        if job == 0 {
            if let Some(s) = &self.scarcity {
                if s.mode != "ordinary" {
                    if let Some(b) = &mut self.boundary {
                        b.withdrawn[0] += amount as i64 - sold - i64::from(s.mode == "ration");
                    }
                    self.stock[0] = (produced - amount as i64) + i64::from(s.mode == "ration");
                }
            }
        }
        self.export_income += paid;
        self.treasury += paid;
        self.firm_cost(job, timber, wage);
        self.firm_sale(job, paid);
        let p = &mut self.people[i];
        let repayment = p.debt.min(1).min(wage - i64::from(employer.is_some()));
        p.debt -= repayment;
        p.coins += wage - repayment;
        self.treasury -= wage - repayment;
        if let Some(j) = employer {
            p.coins -= 1;
            self.people[j].coins += 1
        }
        if repayment + i64::from(employer.is_some()) < wage
            && self.planning.market.advances.contains_key(&i)
        {
            let mut plan = self.planning.plans.remove(&i).unwrap();
            self.settle_advance(i, &mut plan);
            self.planning.plans.insert(i, plan);
        }
        self.experience(i, Some(self.people[i].coins - before), wage);
        true
    }
    pub fn transfer(&mut self, i: Id, j: Id, theft: bool) -> bool {
        if !self.local(i, j) || i == j {
            return false;
        }
        let (a, b) = if theft { (j, i) } else { (i, j) };
        if self.people[a].coins == 0 {
            return false;
        }
        if !self.ledger.between(
            self.clock.now,
            if theft {
                economy::Reason::Theft
            } else {
                economy::Reason::Gift
            },
            &mut self.people,
            a,
            b,
            economy::Asset::Coin,
            1,
            None,
        ) {
            return false;
        }
        if !theft {
            let t = self.people[j].tie(i);
            t.trust = (t.trust + 10).min(100)
        }
        self.record(i, Some(j), if theft { "theft" } else { "gift" }, &[]);
        true
    }
}
impl World {
    pub fn damage(&mut self, a: Option<Id>, v: Id, amount: i32) -> bool {
        self.damage_with_evidence(a, v, amount, a.is_some())
    }
    pub fn damage_with_evidence(&mut self, a: Option<Id>, v: Id, amount: i32, blood: bool) -> bool {
        if amount <= 0
            || self.people[v].health == 0
            || a.is_some_and(|i| i == v || !self.local(i, v))
        {
            return false;
        }
        let p = &mut self.people[v];
        p.health = (p.health - amount).max(0);
        p.injuries += amount;
        if p.health > 0 {
            p.emotions[0] = 90;
            if let Some(i) = a {
                p.tie(i).resentment = 100;
                let event = self.record(i, Some(v), "attack", &[self.people[i].last]);
                self.situations.entry(v).or_default().threat = Some((i, self.clock.now + DAY));
                self.interrupt(v, event);
            }
            return true;
        }
        let site = p.site;
        p.destination = None;
        p.activity = "dead".into();
        self.cancel_services(v);
        self.close_membership(v);
        self.succeed_owner(v, true);
        self.clock.cancel(v);
        let cause = self.record(
            a.unwrap_or(v),
            Some(v),
            if a.is_some() {
                "killing"
            } else {
                "natural death"
            },
            &[],
        );
        self.stop_search(v, "Died during search.");
        self.close_advances(v);
        self.finish_capital(v);
        self.drop_plane(v, cause);
        let evidence = a.filter(|_| draw(self.seed, self.clock.now, v, 71) % 100 < 42);
        self.bodies.push(Body {
            victim: v,
            site,
            cause,
            evidence,
            hidden: false,
            blood,
            cleared: false,
            found_at: None,
            heir: None,
        });
        for i in self.present[site].clone() {
            if self.people[i].health == 0 || self.people[i].destination.is_some() {
                continue;
            }
            if site == 1
                && Some(i) != a
                && (!self.sight_line(i, v) || self.people[i].activity == "sleep")
            {
                self.hear_impact(i, v, cause);
                continue;
            }
            let s = if a == Some(i) {
                self.people[i].emotions[5] = 80;
                a
            } else if a.is_some_and(|j| !self.sight_line(i, j)) {
                None
            } else if a.is_some() && draw(self.seed, self.clock.now, i, 72) % 100 < 12 {
                Some((i + 1) % self.people.len())
            } else {
                a
            };
            if Some(i) != a && self.people[i].activity == "sleep" {
                self.learn(i, v, None, "sound", i, 40, cause);
            } else {
                self.learn(i, v, s, "sight", i, 95, cause);
            }
            let observation = self.people[i].beliefs.back().unwrap().cause;
            if self.people[i].activity != "sleep" || a == Some(i) {
                self.imprint(i, self.bodies.len() - 1, observation);
            }
            self.interrupt(i, observation);
        }
        true
    }
    pub(crate) fn settle_estate(&mut self, v: Id, cause: u64) {
        let Some(k) = self
            .bodies
            .iter()
            .position(|b| b.victim == v && b.heir.is_none())
        else {
            return;
        };
        if let Some(h) = self.successor(v) {
            self.bodies[k].heir = Some(h);
            for o in &mut self.owners {
                if *o == v {
                    *o = h
                }
            }
            let coins = self.people[v].coins;
            if coins > 0 {
                assert!(self.ledger.between(
                    self.clock.now,
                    economy::Reason::Inheritance,
                    &mut self.people,
                    v,
                    h,
                    economy::Asset::Coin,
                    coins,
                    None
                ));
            }
            let settlement = self.record(v, Some(h), &format!("estate {coins} coins"), &[cause]);
            self.inherit_plane(v, h, settlement);
            if let Some(c) = &mut self.production {
                for t in &mut c.planes {
                    if t.owner == v {
                        t.owner = h;
                    }
                    if t.partner == Some(v) {
                        t.partner = Some(h);
                    }
                    if t.partner == Some(t.owner) {
                        t.partner = None;
                    }
                }
            }
            if let Some(s) = &mut self.society {
                for g in 0..12 {
                    let units = self.people[v].inventory[g];
                    if units > 0 {
                        assert!(self.ledger.between(
                            self.clock.now,
                            economy::Reason::Inheritance,
                            &mut self.people,
                            v,
                            h,
                            economy::Asset::Good(g),
                            i64::from(units),
                            None
                        ));
                    }
                }
                if let Some(id) = s.debts[v].take().and_then(|d| d.claim) {
                    self.ledger.extinguish(id);
                }
                for slot in &mut s.debts {
                    if let Some(d) = slot.as_mut().filter(|d| d.lender == v) {
                        if d.claim.is_some_and(|id| !self.ledger.inherit(id, h)) {
                            *slot = None;
                        } else {
                            d.lender = h;
                        }
                    }
                }
            }
        }
    }
    pub fn observe(&mut self, i: Id) {
        let site = self.people[i].site;
        if self.people[i].destination.is_some() || self.people[i].health == 0 {
            return;
        }
        self.remember_tool(i);
        self.notice_plane(i);
        for k in 0..self.bodies.len() {
            let b = &self.bodies[k];
            if b.cleared
                || b.site != site
                || !self.sight_line(i, b.victim)
                || (b.hidden
                    && (i == 0
                        || draw(self.seed, self.clock.now, i, 88) % 10000
                            >= self.people[i].traits[4] as u64))
            {
                continue;
            }
            let v = b.victim;
            let cause = b.cause;
            let evidence = b.evidence;
            if !self.people[i]
                .beliefs
                .iter()
                .any(|m| m.victim == v && matches!(m.via.as_str(), "body" | "sight"))
            {
                self.learn(i, v, evidence, "body", i, 80, cause);
                if evidence.is_none() && self.people[i].traits[4] > 75 {
                    if let Some(j) = self.people[i]
                        .ties
                        .iter()
                        .find(|x| x.resentment > 35 && x.other != v)
                        .map(|x| x.other)
                    {
                        let parent = self.people[i].beliefs.back().unwrap().cause;
                        self.learn(i, v, Some(j), "inference", i, 45, parent);
                    }
                }
            }
            let observation = self.people[i]
                .beliefs
                .iter()
                .rev()
                .find(|m| m.victim == v && matches!(m.via.as_str(), "body" | "sight"))
                .map(|m| m.cause)
                .unwrap_or_else(|| self.record(i, Some(v), "body confirmed", &[cause]));
            self.imprint(i, k, observation);
            if i != 0 {
                let when = *self.bodies[k].found_at.get_or_insert(self.clock.now);
                if self.society.is_none() {
                    if self.clock.now >= when + DAY && self.reports.iter().any(|r| r.1 == v) {
                        self.clear_scene(v);
                    }
                }
            }
            if i != 0 && !self.living() {
                self.settle_estate(v, cause);
            }
        }
        if self.people[i].job == 9 && site == 10 {
            if let Some(&(j, v, s, e)) = self.reports.last() {
                self.learn(i, v, s, "investigation", j, 65, e)
            }
        }
        if let Some(j) = self.people[i].employer {
            if let Some(m) = self.people[i].beliefs.iter().find(|m| m.victim == j) {
                let e = m.cause;
                self.people[i].employer = None;
                if self.society.is_none() && self.people[i].traits[6] < 50 {
                    self.people[i].job = 3
                }
                self.record(i, Some(j), "left service", &[e]);
            }
        }
    }
    pub fn stage(&mut self, witness: bool) {
        self.planning.plans.retain(|i, p| {
            p.phase = Phase::Idle;
            p.kits > 0 || self.planning.market.advances.contains_key(i)
        });
        self.planning.sightings.clear();
        for i in self.present[1].clone() {
            if self.people[i].health > 0 {
                self.place(i, 0)
            }
        }
        for i in 0..if witness { 3 } else { 2 } {
            self.place(i, 1);
            self.people[i].activity = if self.people[i].job == 1 {
                "work"
            } else {
                "present"
            }
            .into();
        }
        if self.people[1].job == 1 {
            self.start_plane(1);
        }
    }
    pub fn scenario(&mut self, case: &str) {
        if STUDY.contains(&case) {
            self.study_case(case);
            return;
        }
        self.stage(false);
        match case {
            "alive" => {}
            "natural" => {
                self.damage(None, 1, 100);
            }
            "alone" | "witness" | "hide" => {
                self.damage(Some(0), 1, 100);
                if case == "hide" {
                    self.hide(0);
                }
            }
            _ => panic!("unknown case"),
        }
    }
    pub fn hide(&mut self, i: Id) -> bool {
        let Some(b) = self
            .bodies
            .iter_mut()
            .find(|b| b.site == self.people[i].site && !b.hidden && !b.cleared)
        else {
            return false;
        };
        b.hidden = true;
        let v = b.victim;
        let e = b.cause;
        self.record(i, Some(v), "conceal", &[e]);
        true
    }
}
impl World {
    pub fn player(&mut self, line: &str) -> serde_json::Value {
        let mut words = line.split_whitespace();
        let cmd = words.next().unwrap_or("");
        let n = words
            .next()
            .and_then(|x| x.parse::<usize>().ok())
            .unwrap_or(usize::MAX);
        let s = self.people[0].site;
        let ok = match cmd {
            "wait" if n <= 5256000 => {
                self.advance(n as u64);
                true
            }
            "go" if n < self.places.len() => {
                let d = self.travel(0, n);
                self.advance(d);
                self.place(0, n);
                true
            }
            "look" => true,
            "hide" => self.hide(0),
            "work" => self.work(0),
            "buy" if n < 12 => self.buy(0, n),
            "report" => self.report(0),
            "hire" if SITES.contains(&s) => {
                self.people[0].job = SITES.iter().position(|&x| x == s).unwrap();
                true
            }
            "accuse" if n < self.people.len() && s == 10 => {
                if let Some(m) = self.people[0].beliefs.back() {
                    let v = m.victim;
                    let e = m.cause;
                    let id = self.record(0, Some(n), "accusation", &[e]);
                    if self.reports.len() >= 2048 {
                        self.reports.remove(0);
                    }
                    self.reports.push((0, v, Some(n), id));
                    true
                } else {
                    false
                }
            }
            _ if n > 0 && n < self.people.len() && self.local(0, n) => match cmd {
                "threaten" => self.threaten(0, n),
                "gift" | "steal" => self.transfer(0, n, cmd == "steal"),
                "attack" | "kill" => {
                    self.damage(Some(0), n, if cmd == "attack" { 25 } else { 100 })
                }
                "talk" => {
                    self.tell(0, n, None);
                    self.tell(n, 0, None);
                    true
                }
                "lie" => words
                    .next()
                    .and_then(|x| x.parse().ok())
                    .is_some_and(|j| j < self.people.len() && self.tell(0, n, Some(j))),
                _ => false,
            },
            _ => false,
        };
        if ok && matches!(cmd, "work" | "steal" | "attack") {
            self.advance(120);
        }
        if ok && cmd == "work" {
            self.finish_plane(0);
        }
        if cmd != "hide" {
            self.observe(0)
        }
        let p = &self.people[0];
        serde_json::json!({"ok":ok,"minute":self.clock.now,"at":self.places[p.site],"map":self.places,"coins":p.coins,"bag":p.inventory,"job":JOBS[p.job],"nearby":self.present[p.site].iter().filter(|&&i|i!=0&&self.local(0,i)).map(|&i|(i,&self.people[i].name)).collect::<Vec<_>>(),"heard":p.beliefs.iter().map(|m|(m.victim,m.suspect,m.source)).collect::<Vec<_>>()})
    }
    pub fn hash(&self) -> String {
        format!(
            "{:016x}",
            serde_json::to_vec(self)
                .unwrap()
                .into_iter()
                .fold(14695981039346656037u64, |a, b| (a ^ b as u64)
                    .wrapping_mul(1099511628211))
        )
    }
}

#[cfg(test)]
mod calendar_regression {
    use super::*;
    #[test]
    fn fatal_confrontation_only_schedules_the_immediate_response() {
        let mut w = World::new(7, 50);
        w.enable_field();
        for i in [1, 2] {
            w.place(i, 0);
        }
        w.people[1].health = 25;
        w.learn(2, 3, Some(1), "testimony", 4, 95, 0);
        let p = &mut w.people[2];
        p.traits[3] = 100;
        p.emotions[1] = 90;
        p.plan = 5;
        p.activity = "looking for company".into();
        w.clock.cancel(2);
        w.clock.add(w.clock.now, 2);
        w.advance(0);
        assert_eq!(w.people[1].health, 0);
        assert_eq!(w.clock.entries.iter().filter(|e| e.2 == 2).count(), 1);
        assert_eq!(w.intents[&2].need, "Safety");
        w.check();
    }
}
