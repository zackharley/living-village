//! Shared offers resolve in calendar order. No reservation while travelling.
use super::*;
use std::collections::BTreeMap;

pub const HAMMER_LIFE: u8 = 24;
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Market {
    /// Counterfactual switch used by the offline crisis comparison only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disable_safe_wage: bool,
    pub last_job: Option<(u64, Id)>,
    pub wear: BTreeMap<Id, u8>,
    // Borrower -> (lender, originating event). Each advance is one coin.
    pub advances: BTreeMap<Id, (Id, u64)>,
}
impl World {
    pub(crate) fn job_interval(&self) -> u64 {
        if self.living() { 180 } else { 360 }
    }
    pub fn job_open(&self) -> bool {
        let interval = self.job_interval();
        self.treasury > 0
            && self
                .planning
                .market
                .last_job
                .is_none_or(|(at, _)| at / interval != self.clock.now / interval)
    }
    pub(crate) fn hammer_ready(&mut self, i: Id) -> bool {
        let wear = self.planning.market.wear.entry(i).or_default();
        if *wear == HAMMER_LIFE {
            if self.people[i].inventory[9] > 0 {
                self.people[i].inventory[9] -= 1
            } else if let Some(plan) = self.planning.plans.get_mut(&i).filter(|p| p.kits > 0) {
                plan.kits -= 1
            } else {
                return false;
            }
            *wear = 0;
            if let Some(b) = &mut self.boundary {
                b.tools_used += 1;
            }
        }
        *wear += 1;
        true
    }
    pub(crate) fn seek_hammer(&mut self, i: Id) -> bool {
        let p = &self.people[i];
        if p.job != 2
            || p.site != SITES[2]
            || p.destination.is_some()
            || self.work_block(i).is_some()
            || self.treasury < 2
            || p.fatigue >= 95
            || (p.hunger >= 95 && p.inventory[0] > 0)
            || self.planning.market.wear.get(&i) != Some(&HAMMER_LIFE)
        {
            return false;
        }
        let plan = self.planning.plans.entry(i).or_default();
        plan.options.clear();
        plan.note(
            self.clock.now,
            "Hammer worn out. Seek tools or wages at market.",
        );
        self.travel_plan(i, 0, Phase::Check, "seeking tools");
        true
    }
    fn lender(&self, i: Id) -> Option<Id> {
        if self.planning.market.advances.contains_key(&i) {
            return None;
        }
        self.present[0].iter().copied().find(|&j| {
            j != 0
                && j != i
                && self.local(i, j)
                && self.people[j].activity != "sleep"
                && self.people[j].coins >= 5
                && self.people[i].trust(j) >= 50
                && self.people[j].trust(i) >= 60
                && self.work_block(j).is_none()
        })
    }
    pub(crate) fn settle_advance(&mut self, i: Id, plan: &mut Plan) {
        if let Some((j, cause)) = self.planning.market.advances.remove(&i) {
            self.people[i].coins -= 1;
            self.people[j].coins += 1;
            let tie = self.people[j].tie(i);
            tie.trust = (tie.trust + 3).min(100);
            self.record(i, Some(j), "repaid tool advance", &[cause]);
            plan.repaid += 1;
            plan.note(
                self.clock.now,
                format!("Repaid {} from wages.", self.people[j].name),
            );
        }
    }
    pub(crate) fn close_advances(&mut self, v: Id) {
        self.planning.market.advances.retain(|&i, &mut (j, cause)| {
            if i == v || j == v {
                if let Some(p) = self.planning.plans.get_mut(&i) {
                    p.note(
                        self.clock.now,
                        format!("Advance #{} closed on death.", cause),
                    );
                }
                false
            } else {
                true
            }
        });
    }
    pub(crate) fn pay_labour(&mut self, i: Id, plan: &mut Plan) {
        assert!(
            self.job_open()
                && self.people[i].health > 0
                && self.people[i].site == 0
                && self.people[i].destination.is_none()
        );
        let t = self.clock.now;
        self.planning.market.last_job = Some((t, i));
        self.ledger.cash(
            t,
            economy::Reason::Casual,
            economy::Entity::Village,
            economy::Entity::Resident(i),
            1,
            &mut self.treasury,
            &mut self.people[i].coins,
        );
        self.contribute(i, 1);
        plan.labour += 1;
        plan.note(t, "Accepted market work for one coin.");
        self.settle_advance(i, plan);
    }
    pub(crate) fn market_choice(
        &mut self,
        i: Id,
        plan: &mut Plan,
        delay: u64,
    ) -> (Phase, Option<Id>, &'static str, u64) {
        let t = self.clock.now;
        let p = &self.people[i];
        debug_assert!(p.site == 0 && p.destination.is_none() && p.health > 0);
        let price = self.price(9);
        let mut scores = vec![("Rest", p.fatigue / 2)];
        if self.job_open() {
            scores.push((
                "Day labour",
                38 + p.traits[9] / 3 + if p.coins < 5 { 35 } else { 0 },
            ));
        } else {
            plan.note(t, "No paid market shift available.");
        }
        let lender = if self.stock[9] > 0 && p.coins + 1 == price {
            self.lender(i)
        } else {
            None
        };
        if self.stock[9] > 0 && (p.coins >= price || lender.is_some()) && plan.kits == 0 {
            let value = 40 + p.traits[8] / 3 + p.coins.min(15) as i32 - price as i32 * 5;
            scores.push((
                if lender.is_some() {
                    "Buy on credit"
                } else {
                    "Buy kit"
                },
                value + if p.job == 2 { 40 } else { 0 },
            ));
        } else if self.stock[9] == 0 {
            plan.note(t, "Tool stall sold out.");
        } else if p.coins < price {
            plan.note(t, "Cannot afford tools. No suitable advance.");
        }
        let choice = plan.choose(scores);
        if matches!(choice.as_str(), "Buy kit" | "Buy on credit") {
            // One checked transition. No clock step between funding and purchase.
            if let Some(j) = lender {
                self.people[j].coins -= 1;
                self.people[i].coins += 1;
                let event = self.record(j, Some(i), "advanced one coin for tools", &[]);
                self.planning.market.advances.insert(i, (j, event));
                plan.note(
                    t,
                    format!("Owe {} one coin from wages.", self.people[j].name),
                );
            }
            assert!(self.buy(i, 9));
            self.people[i].inventory[9] -= 1;
            plan.kits = 1;
            plan.bought += 1;
            let job = self.people[i].job;
            let item = if job == 2 {
                "replacement hammer"
            } else {
                "one-shift kit"
            };
            plan.note(t, format!("Paid {price} for a {item}."));
            (Phase::Return, Some(SITES[job]), "bringing tools back", 0)
        } else if choice == "Day labour" && self.job_open() {
            self.pay_labour(i, plan);
            (Phase::Idle, None, "market labour", delay)
        } else {
            plan.note(t, "No worthwhile work. End the search.");
            (Phase::Idle, None, "rest", delay)
        }
    }
}

pub const MARKET_CASES: [&str; 4] = ["kit_race", "job_race", "credit", "refused"];
impl World {
    /// Matched queue with controlled occupations, preferences, needs and trust.
    pub fn stage_market(&mut self, case: &str) {
        assert!(MARKET_CASES.contains(&case));
        self.stage(true);
        assert!(self.set_plane(1, true) && self.pick_plane(0));
        self.planning.market.last_job = None;
        self.stock[9] = if case == "job_race" { 0 } else { 1 };
        let credit = matches!(case, "credit" | "refused");
        self.people[5].job = 2;
        self.people[5].inventory[9] = 0;
        self.planning.market.wear.insert(5, HAMMER_LIFE);
        let smith_first = credit || draw(self.seed, self.clock.now, 5, 184) % 2 == 1;
        for i in [2, 5] {
            self.place(i, 0);
            let p = &mut self.people[i];
            p.hunger = 10;
            p.fatigue = 10;
            p.coins = if credit && i == 5 { 2 } else { 15 };
            p.debt = 0;
            p.traits[8] = 95;
            p.traits[9] = 5;
            let plan = self.planning.plans.entry(i).or_default();
            plan.phase = Phase::Check;
            plan.note(
                self.clock.now,
                if i == 5 {
                    "Hammer worn out. Waiting at market."
                } else {
                    "Plane missing. Waiting at market."
                },
            );
            p.activity = "waiting at market".into();
            self.clock.cancel(i);
            self.clock.add(
                self.clock.now + if (i == 5) == smith_first { 5 } else { 10 },
                i,
            );
        }
        if credit {
            self.place(3, 0);
            self.people[3].activity = "at market".into();
            self.people[3].coins = 10;
            self.people[5].tie(3).trust = 80;
            self.people[3].tie(5).trust = if case == "credit" { 80 } else { 20 };
            self.clock.cancel(3);
            self.clock.add(self.clock.now + 90, 3);
        }
    }
}
