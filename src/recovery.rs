//! A bounded, interruptible plan to earn a shift when the bench is empty.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub struct Lead {
    pub site: Id,
    pub at: u64,
    pub source: Id,
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug, Default)]
pub enum Phase {
    #[default]
    Idle,
    Search,
    Ask,
    Check,
    Return,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Plan {
    pub phase: Phase,
    pub trace: VecDeque<(u64, String)>,
    pub omitted: u64,
    pub options: Vec<(String, i32)>,
    pub lead: Option<Lead>,
    pub kits: u8,
    pub recovered: u64,
    pub bought: u64,
    pub labour: u64,
    pub borrowed: u64,
}
impl Plan {
    fn note(&mut self, t: u64, text: impl Into<String>) {
        if self.trace.len() == 12 {
            self.trace.pop_front();
            self.omitted += 1
        }
        self.trace.push_back((t, text.into()));
    }
    fn choose(&mut self, options: Vec<(&str, i32)>) -> String {
        self.options = options
            .into_iter()
            .map(|(name, n)| (name.to_owned(), n))
            .collect();
        self.options.iter().max_by_key(|x| x.1).unwrap().0.clone()
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Planning {
    pub plans: BTreeMap<Id, Plan>,
    pub sightings: BTreeMap<Id, Lead>,
    pub kit_user: Option<Id>,
}
impl World {
    pub(crate) fn remember_tool(&mut self, i: Id) {
        let sees = match self.plane.location {
            Location::Floor { .. } => self.can_take_plane(i),
            Location::Carried { actor } => self.local(i, actor),
            _ => false,
        };
        if sees && self.people[i].activity != "sleep" {
            self.planning.sightings.insert(
                i,
                Lead {
                    at: self.clock.now,
                    site: self.people[i].site,
                    source: i,
                },
            );
        }
    }
    fn available_lender(&self, i: Id) -> Option<Id> {
        if let Location::Carried { actor } = self.plane.location {
            if actor != 0
                && actor != i
                && self.local(i, actor)
                && self.people[actor].activity != "sleep"
            {
                return Some(actor);
            }
        }
        None
    }
    fn try_loan(&mut self, i: Id, plan: &mut Plan) -> bool {
        let Some(j) = self.available_lender(i) else {
            return false;
        };
        let t = self.clock.now;
        if self.people[j].trust(i) < 35 || self.people[j].job == 1 || self.work_block(j).is_some() {
            plan.note(t, format!("{} declined to lend", self.people[j].name));
            return false;
        }
        // Re-check custody and locality in the same transition. The original
        // owner's title survives a loan. Tools go back to the shared bench.
        self.loan_plane(j, i);
        plan.borrowed += 1;
        plan.note(t, format!("Borrowed from {}", self.people[j].name));
        true
    }
    pub(crate) fn stop_search(&mut self, i: Id, reason: &str) {
        if let Some(plan) = self.planning.plans.get_mut(&i) {
            if plan.phase != Phase::Idle {
                plan.phase = Phase::Idle;
                plan.note(self.clock.now, reason);
            }
        }
    }
    fn schedule_plan(&mut self, i: Id, phase: Phase, label: &str, delay: u64) {
        self.planning.plans.get_mut(&i).unwrap().phase = phase;
        self.people[i].activity = label.to_owned();
        self.clock.add(self.clock.now + delay.max(1), i);
    }
    fn travel_plan(&mut self, i: Id, site: Id, phase: Phase, label: &str) {
        let delay = self.travel(i, site);
        self.schedule_plan(i, phase, label, delay);
    }
    // Experiment fixture. Only the initial shift and placement are staged.
    pub fn stage_missing_tool(&mut self, case: &str) {
        self.stage(true);
        assert!(self.set_plane(1, true));
        if case == "lender" {
            self.place(3, 1);
            self.people[3].activity = "present".into();
            assert!(self.pick_plane(3));
        } else {
            assert!(self.pick_plane(0));
            self.place(0, 0);
            if case == "lost" {
                assert!(self.set_plane(0, false))
            }
        }
        if !self.work(2) {
            let due = self
                .clock
                .entries
                .iter()
                .find(|e| e.2 == 2)
                .map(|e| e.0)
                .unwrap();
            self.clock.cancel(2);
            if !self.start_search(2) {
                self.clock.add(due, 2);
            }
        }
    }
    pub(crate) fn start_search(&mut self, i: Id) -> bool {
        let p = &self.people[i];
        if i == 0
            || p.job != 1
            || !self.at_bench(i)
            || self.work_block(i).is_some()
            || (p.hunger >= 95 && p.inventory[0] > 0)
            || p.fatigue >= 95
            || self.treasury < 2
            || self.can_take_plane(i)
            || self.plane.holder() == Some(i)
        {
            return false;
        }
        // A visibly occupied bench calls for waiting, not a missing-tool search.
        if self.planning.kit_user.is_some_and(|j| self.local(i, j))
            || matches!(self.plane.location,Location::Using{actor} if self.local(i,actor))
        {
            return false;
        }
        let plan = self.planning.plans.entry(i).or_default();
        if plan.phase != Phase::Idle {
            return false;
        }
        plan.options.clear();
        plan.lead = None;
        plan.note(
            self.clock.now,
            "No plane at the bench. Search the workshop.",
        );
        if p.hunger >= 95 {
            plan.note(
                self.clock.now,
                "No food at hand. Need income or a trip to market.",
            );
        }
        self.schedule_plan(i, Phase::Search, "searching workshop", 10);
        true
    }
    fn resume_shift(&mut self, i: Id, delay: u64) {
        let t = self.clock.now;
        let ok = self.work(i);
        let plan = self.planning.plans.get_mut(&i).unwrap();
        if ok {
            plan.recovered += 1;
            plan.note(t, "Back at work. Two boards produced.");
        } else {
            plan.note(t, "Bench unavailable on return. End this attempt.");
        }
        self.schedule_plan(
            i,
            Phase::Idle,
            if ok { "work" } else { "waiting for bench" },
            delay,
        );
    }
    fn check_lead(&self, i: Id, l: Lead) -> bool {
        self.clock.now.saturating_sub(l.at) <= 240 && l.site != self.people[i].site
    }
    fn ask(&self, i: Id) -> Option<Lead> {
        let p = &self.people[i];
        self.present[p.site]
            .iter()
            .copied()
            .filter(|&j| {
                j != i
                    && j != 0
                    && self.local(i, j)
                    && p.trust(j) >= 30
                    && self.people[j].trust(i) >= 30
                    && self.people[j].activity != "sleep"
            })
            .filter_map(|j| self.planning.sightings.get(&j).copied())
            .filter(|&l| self.check_lead(i, l))
            .max_by_key(|l| l.at)
    }
    pub(crate) fn continue_search(&mut self, i: Id, delay: u64) -> bool {
        let Some(phase) = self.planning.plans.get(&i).map(|p| p.phase) else {
            return false;
        };
        if phase == Phase::Idle {
            return false;
        }
        let t = self.clock.now;
        let p = &self.people[i];
        if p.job != 1
            || self.work_block(i).is_some()
            || (p.hunger >= 95 && p.inventory[0] > 0)
            || p.fatigue >= 95
        {
            self.stop_search(i, "Safety or urgent needs took priority.");
            return false;
        }
        let site = p.site;
        let mut plan = self.planning.plans.remove(&i).unwrap();
        let next = match phase {
            Phase::Search | Phase::Ask | Phase::Return if site == 1 => {
                if phase == Phase::Return
                    || self.can_take_plane(i)
                    || self.plane.holder() == Some(i)
                {
                    if phase != Phase::Return {
                        plan.note(t, "The plane is here. Retry the bench.")
                    }
                    self.planning.plans.insert(i, plan);
                    self.resume_shift(i, delay);
                    return true;
                }
                if phase == Phase::Ask {
                    if let Some(l) = self.ask(i) {
                        plan.note(
                            t,
                            format!(
                                "{} saw it at {}",
                                self.people[l.source].name, self.places[l.site]
                            ),
                        );
                        plan.lead = Some(l);
                    } else {
                        plan.note(t, "No reliable answer nearby.")
                    }
                }
                if let Some(l) = self
                    .planning
                    .sightings
                    .get(&i)
                    .copied()
                    .filter(|&l| self.check_lead(i, l))
                {
                    if plan.lead.is_none_or(|old| old.at < l.at) {
                        plan.lead = Some(l)
                    }
                }
                let mut scores = vec![
                    ("Market", 48 + p.traits[8] / 4 - self.roads[1] as i32 / 3),
                    ("Rest", p.fatigue / 2),
                ];
                if phase == Phase::Search
                    && self.present[site]
                        .iter()
                        .any(|&j| j != 0 && j != i && self.local(i, j))
                {
                    scores.push(("Ask", 40 + p.traits[9] / 2));
                }
                if let Some(j) = self.available_lender(i).filter(|_| phase == Phase::Search) {
                    scores.push(("Borrow", 65 + p.trust(j) / 2))
                }
                if plan.lead.is_some() {
                    scores.push(("Follow lead", 98))
                }
                let action = plan.choose(scores);
                if action == "Borrow" && self.try_loan(i, &mut plan) {
                    self.planning.plans.insert(i, plan);
                    self.resume_shift(i, delay);
                    return true;
                }
                if action == "Ask" || action == "Borrow" {
                    plan.note(t, "Ask nearby workers about the missing plane.");
                    (Phase::Ask, None, "asking around", 8)
                } else if action == "Rest" {
                    plan.note(t, "Too tired for another trip.");
                    (Phase::Idle, None, "rest", delay)
                } else {
                    let goal = plan.lead.map_or(0, |l| l.site);
                    plan.note(
                        t,
                        format!("Check {} for the plane or other work.", self.places[goal]),
                    );
                    (Phase::Check, Some(goal), "looking for plane", 0)
                }
            }
            Phase::Check => {
                if site == 0
                    && self.people[i].hunger >= 95
                    && self.people[i].inventory[0] == 0
                    && self.buy(i, 0)
                {
                    self.people[i].inventory[0] -= 1;
                    self.people[i].hunger = 0;
                    plan.note(t, "Bought and ate bread before looking for work.");
                }
                if self.plane.holder() == Some(i)
                    || self.pick_plane(i)
                    || self.try_loan(i, &mut plan)
                {
                    plan.note(t, "Plane secured. Return to the workshop.");
                    (Phase::Return, Some(1), "bringing plane back", 0)
                } else {
                    if plan.lead.take().is_some() {
                        plan.note(t, "Lead failed on arrival. Discard it.");
                        self.planning.sightings.remove(&i);
                    }
                    if site != 0 {
                        plan.note(t, "Try the market instead.");
                        (Phase::Check, Some(0), "seeking tools", 0)
                    } else {
                        let p = &self.people[i];
                        let price = self.price(9);
                        let mut scores = vec![("Rest", p.fatigue / 2)];
                        if self.treasury > 0 {
                            scores.push((
                                "Day labour",
                                38 + p.traits[9] / 3 + if p.coins < 5 { 35 } else { 0 },
                            ))
                        }
                        if self.stock[9] > 0 && p.coins >= price && plan.kits == 0 {
                            scores.push((
                                "Buy kit",
                                40 + p.traits[8] / 3 + (p.coins.min(15) as i32) - price as i32 * 5,
                            ))
                        }
                        let choice = plan.choose(scores);
                        if choice == "Buy kit" && self.buy(i, 9) {
                            self.people[i].inventory[9] -= 1;
                            plan.kits = 1;
                            plan.bought += 1;
                            plan.note(t, format!("Paid {price} for a one-shift kit."));
                            (Phase::Return, Some(1), "bringing tools back", 0)
                        } else if choice == "Day labour" && self.treasury > 0 {
                            self.treasury -= 1;
                            self.people[i].coins += 1;
                            plan.labour += 1;
                            plan.note(t, "Accepted market work for one coin.");
                            (Phase::Idle, None, "market labour", delay)
                        } else {
                            plan.note(t, "No worthwhile work. End the search.");
                            (Phase::Idle, None, "rest", delay)
                        }
                    }
                }
            }
            _ => {
                plan.note(t, "Plans changed. Stop searching.");
                (Phase::Idle, None, "rest", delay)
            }
        };
        self.planning.plans.insert(i, plan);
        if let Some(to) = next.1 {
            self.travel_plan(i, to, next.0, next.2)
        } else {
            self.schedule_plan(i, next.0, next.2, next.3)
        }
        true
    }
}
