//! Private testimony and personal decisions. Only settlement reads another bag.
use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct LoafLead {
    pub who: Id,
    pub source: Id,
    pub at: u64,
    pub confidence: i32,
}
impl LoafLead {
    fn strength(self, t: u64) -> i32 {
        self.confidence - (t.saturating_sub(self.at) / 20).min(100) as i32
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mind {
    pub damage_due: Option<u64>,
    pub since: Option<u64>,
    pub denied: Vec<(Id, u64)>,
    pub retry: u64,
    pub failures: u32,
    pub clues: Vec<LoafLead>,
    pub note: String,
}
impl Mind {
    fn learn(&mut self, c: LoafLead, t: u64) {
        if c.strength(t) < 20 {
            return;
        }
        self.clues.retain(|x| x.strength(t) >= 20);
        if let Some(old) = self.clues.iter_mut().find(|x| x.who == c.who) {
            if old.strength(t) >= c.strength(t) {
                return;
            }
            *old = c;
        } else {
            self.clues.push(c);
        }
        self.clues.sort_by_key(|x| std::cmp::Reverse(x.strength(t)));
        self.clues.truncate(12);
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Scarcity {
    pub minds: Vec<Mind>,
    pub mode: String,
}
impl World {
    pub fn begin_survival(&mut self, mode: &str) {
        self.scarcity = Some(Scarcity {
            minds: vec![Mind::default(); self.people.len()],
            mode: mode.into(),
        });
    }
    pub(crate) fn seen_loaf(&mut self, j: Id) {
        if self.scarcity.as_ref().is_some_and(|s| s.mode == "hidden") {
            return;
        }
        if self.scarcity.is_none() || j == 0 {
            return;
        }
        for i in 1..self.people.len() {
            if i != j && self.local(i, j) && self.people[i].activity != "sleep" {
                let t = self.clock.now;
                self.scarcity.as_mut().unwrap().minds[i].learn(
                    LoafLead {
                        who: j,
                        source: j,
                        at: t,
                        confidence: 90,
                    },
                    t,
                );
            }
        }
    }
}
#[test]
fn evidence_fades_and_stays_bounded() {
    let mut m = Mind::default();
    for who in 0..20 {
        m.learn(
            LoafLead {
                who,
                source: who,
                at: 0,
                confidence: 90,
            },
            0,
        );
    }
    assert_eq!(m.clues.len(), 12);
    assert!(m.clues[0].strength(2 * DAY) < 20);
}
impl World {
    pub(crate) fn pass_word(&mut self, i: Id, j: Id) {
        let Some(s) = &mut self.scarcity else { return };
        let t = self.clock.now;
        if j == 0 || self.people[j].activity == "sleep" {
            return;
        }
        let Some(mut c) = s.minds[i]
            .clues
            .iter()
            .find(|c| c.who != j && c.source != j && c.strength(t) >= 40)
            .copied()
        else {
            return;
        };
        let trust = self.people[j]
            .ties
            .iter()
            .find(|l| l.other == i)
            .map_or(38, |l| l.trust);
        if trust < 25 {
            return;
        }
        let mut lie = false;
        if self.people[i].traits[0] < 20 && draw(self.seed, t, i, 801) % 3 == 0 {
            if let Some(tie) = self.people[i]
                .ties
                .iter()
                .find(|l| l.other != 0 && l.other != j && l.other != i && l.other != c.who)
            {
                c.who = tie.other;
                lie = true;
            }
        }
        c.source = i;
        c.confidence = (c.confidence - 12).min(trust + 15);
        if c.strength(t) < 20 {
            return;
        }
        s.minds[j].learn(c, t);
        self.record(
            i,
            Some(j),
            if lie { "misdirection" } else { "word of bread" },
            &[],
        );
    }
}
#[test]
fn hearsay_does_not_overwrite_a_stronger_sighting() {
    let mut m = Mind::default();
    let c = LoafLead {
        who: 3,
        source: 3,
        at: 0,
        confidence: 90,
    };
    m.learn(c, 0);
    m.learn(
        LoafLead {
            source: 2,
            confidence: 55,
            ..c
        },
        12,
    );
    assert_eq!(m.clues[0].source, 3);
}
impl World {
    pub(crate) fn pursue_food(&mut self, i: Id) -> bool {
        let Some(s) = &mut self.scarcity else {
            return false;
        };
        let t = self.clock.now;
        let p = &self.people[i];
        let m = &mut s.minds[i];
        if p.hunger < 80 {
            m.since = None;
            m.denied.clear();
            m.failures = 0;
            return false;
        }
        m.since.get_or_insert(t);
        m.denied.retain(|x| t - x.1 < 480);
        if p.inventory[0] > 0
            || p.destination.is_some()
            || p.fatigue >= 120
            || t < m.retry
            || p.hunger < 100
            || i == 0
        {
            return false;
        }
        let clues = m.clues.clone();
        let refusals = m.denied.clone();
        if self.work_block(i).is_some()
            || self.intents.get(&i).is_some_and(|a| {
                t < a.ask_after
                    || (a.retry_food <= t && p.coins >= a.budget.max(1) && p.hunger < 145)
            })
        {
            return false;
        }
        let local = |c: &LoafLead| {
            c.strength(t) >= 20 && self.local(i, c.who) && self.people[c.who].activity != "sleep"
        };
        let Some(c) = clues
            .iter()
            .copied()
            .find(|c| local(c) && !refusals.iter().any(|x| x.0 == c.who))
        else {
            let Some(c) = clues
                .iter()
                .copied()
                .find(|c| local(c) && refusals.iter().any(|x| x.0 == c.who))
            else {
                return false;
            };
            return self.risk_food(i, c);
        };
        let j = c.who;
        let got = self.share(j, i);
        let note = format!(
            "{} {} after {}.",
            if got {
                "Received bread from"
            } else {
                "No bread from"
            },
            self.people[j].name,
            if c.source == j {
                "a sighting"
            } else {
                "a rumour"
            }
        );
        let m = &mut self.scarcity.as_mut().unwrap().minds[i];
        m.retry = t + 45;
        if !got {
            m.denied.push((j, t));
            m.failures += 1;
            let e = self.record(i, Some(j), "request declined", &[]);
            self.remember_request(i, j, e);
        }
        let a = self.intents.entry(i).or_default();
        a.ask_after = t + 45;
        a.requests += 1;
        a.social = note.clone();
        a.explain(
            t,
            "Food",
            "Critical",
            "Find a meal",
            "Ask a likely owner",
            &note,
            if got { "Eat" } else { "Try another lead" },
        );
        self.schedule_task(i, "asking for bread", 8);
        true
    }
}
impl World {
    pub(crate) fn fast(&mut self, i: Id) -> bool {
        let Some(s) = &mut self.scarcity else {
            return false;
        };
        let m = &mut s.minds[i];
        let t = self.clock.now;
        if self.people[i].hunger < 120 {
            m.damage_due = None;
            return false;
        }
        let due = m.damage_due.get_or_insert(t + DAY);
        if t < *due {
            return false;
        }
        let ticks = 1 + (t - *due) / (DAY / 2);
        *due += ticks * (DAY / 2);
        self.people[i].fatigue = (self.people[i].fatigue + 15).min(150);
        self.record(i, None, "starvation damage", &[]);
        self.damage(None, i, (10 * ticks).min(100) as i32);
        self.people[i].health == 0
    }
}
#[test]
fn meals_cancel_pending_damage() {
    let mut w = World::new(7, 50);
    w.begin_survival("ordinary");
    w.people[2].hunger = 150;
    w.fast(2);
    w.clock.now += DAY;
    w.fast(2);
    w.fast(2);
    assert_eq!(w.people[2].health, 90);
    w.people[2].hunger = 0;
    w.fast(2);
    assert_eq!(w.scarcity.unwrap().minds[2].damage_due, None);
}
impl World {
    fn take_food(&mut self, i: Id, j: Id, kind: &str) -> bool {
        if i == j
            || i == 0
            || j == 0
            || !self.local(i, j)
            || self.people[j].inventory[0] == 0
            || self.people[i].inventory[0] != 0
        {
            return false;
        }
        if !self.ledger.between(
            self.clock.now,
            economy::Reason::Theft,
            &mut self.people,
            j,
            i,
            economy::Asset::Good(0),
            1,
            None,
        ) {
            return false;
        }
        self.record(i, Some(j), kind, &[]);
        true
    }
    fn risk_food(&mut self, i: Id, c: LoafLead) -> bool {
        let t = self.clock.now;
        let j = c.who;
        let p = &self.people[i];
        let m = &self.scarcity.as_ref().unwrap().minds[i];
        let Some(start) = m.since else { return false };
        let bond = p
            .ties
            .iter()
            .find(|x| x.other == j)
            .map_or(0, |x| (x.affection + x.trust) / 4);
        let crowd = (1..self.people.len())
            .filter(|&k| k != i && k != j && self.local(i, k) && self.people[k].activity != "sleep")
            .take(5)
            .count() as i32;
        let pressure = p.hunger - 100
            + ((t - start) / 40).min(45) as i32
            + m.failures.min(6) as i32 * 5
            + p.traits[7] / 3
            + c.strength(t) / 3;
        let cost = 35 + p.traits[0] / 2 + p.traits[2] / 3 + bond + crowd * 6;
        let risk = self.exposure(i, j);
        if pressure > cost && pressure <= cost + risk {
            let s = self.society.as_mut().unwrap();
            s.reconsidered += 1;
            s.notes[i] = format!(
                "Backed down near witnesses rather than risk a dispute with {}",
                self.people[j].name
            );
            let m = &mut self.scarcity.as_mut().unwrap().minds[i];
            m.retry = t + 120;
            m.clues.retain(|x| x.who != j);
            return false;
        }
        if pressure <= cost {
            return false;
        }
        let m = &mut self.scarcity.as_mut().unwrap().minds[i];
        m.retry = t + 180;
        m.clues.retain(|x| x.who != j);
        let force = self.people[i].traits[3] + self.people[i].health / 3 - crowd * 6;
        if force > 80 && self.threaten(i, j) {
            let resist =
                self.people[j].traits[3] + self.people[j].hunger / 4 + self.people[j].health / 4;
            let result = if resist >= force {
                self.record(j, Some(i), "resistance", &[]);
                if pressure - cost > 24 && force > 91 {
                    self.damage(Some(i), j, 25);
                    "Struck"
                } else {
                    "Met resistance from"
                }
            } else if self.take_food(i, j, "extorted bread") {
                "Forced a handover from"
            } else {
                "Found no bread on"
            };
            self.intents.entry(i).or_default().social = format!("{result} {}", self.people[j].name);
            if !self.situations.get(&i).is_some_and(|s| s.pending.is_some()) {
                self.schedule_task(i, "demanding bread", 15);
            }
            return true;
        }
        let spotted = draw(self.seed, t, i, 887) % 100 < (25 + crowd * 12) as u64;
        let got = !spotted && self.take_food(i, j, "bread theft");
        if spotted {
            self.people[j].tie(i).trust = 0;
            self.people[j].tie(i).resentment = 100;
        }
        if !got {
            let event = self.record(i, Some(j), "failed theft", &[]);
            if spotted {
                self.witness(event, i, j, "attempted theft");
            }
        }
        let note = format!(
            "{} {}",
            if got {
                "Stole bread from"
            } else {
                "Failed to steal from"
            },
            self.people[j].name
        );
        self.intents.entry(i).or_default().social = note;
        self.schedule_task(i, "trying to steal bread", 12);
        true
    }
}
#[test]
fn transfer_rechecks_the_bag() {
    let mut w = World::archived_opening(7, true);
    w.people[1].inventory[0] = 1;
    w.people[2].inventory[0] = 0;
    assert!(w.take_food(2, 1, "bread theft"));
    assert!(!w.take_food(2, 1, "bread theft"));
    assert_eq!(w.people[2].inventory[0], 1);
}
impl World {
    pub fn shortage(&mut self, mode: &str) {
        assert_eq!(self.people.len(), 50);
        self.begin_survival(mode);
        if mode == "ordinary" {
            return;
        }
        self.stock[0] = 0;
        if matches!(mode, "ration" | "private") {
            return;
        }
        for p in &mut self.people {
            p.inventory[0] = 0;
        }
        if mode == "none" {
            return;
        }
        let id = |k: u64| 1 + ((self.seed + k) % 49) as usize;
        let s = self.scarcity.as_mut().unwrap();
        for k in 0..10 {
            self.people[id(k)].inventory[0] = 6;
        }
        for i in 1..50 {
            let m = &mut s.minds[i];
            if mode == "false" {
                if i != id(11) && i != id(10) {
                    m.learn(
                        LoafLead {
                            who: id(10),
                            source: id(11),
                            confidence: 65,
                            at: self.clock.now,
                        },
                        self.clock.now,
                    );
                }
            } else if mode == "public" || (mode == "few" && (12..17).any(|k| id(k) == i)) {
                for k in 0..10 {
                    let j = id(k);
                    if i != j {
                        m.learn(
                            LoafLead {
                                who: j,
                                source: j,
                                confidence: 100,
                                at: self.clock.now,
                            },
                            self.clock.now,
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn information_alone_changes_no_inventory() {
    let mut a = World::archived_opening(7, true);
    let mut b = a.clone();
    a.shortage("public");
    b.shortage("false");
    assert_eq!(a.stock, b.stock);
    for (p, q) in a.people.iter().zip(&b.people) {
        assert_eq!(p.inventory, q.inventory);
    }
    assert_eq!(a.scarcity.unwrap().minds[2].clues.len(), 10);
    let j = b.scarcity.unwrap().minds[2].clues[0].who;
    assert_eq!(b.people[j].inventory[0], 0);
}
impl World {
    pub fn food_report(&self, i: Id) -> String {
        let Some(s) = &self.scarcity else {
            return String::new();
        };
        let m = &s.minds[i];
        let mut line = format!(
            "Carrying {} loaves · {} refusals since last meal",
            self.people[i].inventory[0], m.failures
        );
        if let Some(t) = m.since {
            line += &format!("\nSeeking food for {} min", self.clock.now - t);
        }
        let leads = m
            .clues
            .iter()
            .filter(|x| x.strength(self.clock.now) >= 20)
            .collect::<Vec<_>>();
        line += &format!("\nFood leads ({})", leads.len());
        for c in leads.iter().take(3) {
            line += &format!(
                "\n{} · {} · {} min ago",
                self.people[c.who].name,
                if c.source == c.who {
                    "seen".into()
                } else {
                    format!("via {}", self.people[c.source].name)
                },
                self.clock.now - c.at
            );
        }
        line
    }
}
