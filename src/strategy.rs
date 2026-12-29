//! A failed bid for work changes the next plan. Nobody reserves a job remotely.
use super::*;
impl World {
    pub(crate) fn delay_shift(&mut self, i: Id) -> bool {
        let t = self.clock.now;
        let p = &self.people[i];
        let m = self.intents.entry(i).or_default();
        m.failures += 1;
        if m.failures < 3 {
            return false;
        }
        m.failures = 0;
        m.replans += 1;
        let hungry = p.hunger >= 95;
        let seek = t >= m.retry_job && p.site != 0 && p.fatigue < 95;
        let why = if p.job == 1 {
            "Three delays at the bench"
        } else {
            "Three delays at work"
        };
        m.explain(
            t,
            if hungry { "Food" } else { "Livelihood" },
            if hungry { "Critical" } else { "Routine" },
            if hungry {
                "Pay for a meal"
            } else {
                "Earn a wage"
            },
            if seek {
                "Ask for market work"
            } else {
                "Pause before retrying"
            },
            why,
            if seek {
                "Check the offer at market"
            } else {
                "Reconsider after resting"
            },
        );
        m.previous = why.into();
        if seek {
            m.seeking = true;
            let d = self.travel(i, 0);
            self.clock.add(t + d, i);
        } else {
            self.schedule_task(i, "taking a break", 30 + draw(self.seed, t, i, 711) % 31);
        }
        true
    }

    pub(crate) fn resolve_bid(&mut self, i: Id, cancel: bool) -> bool {
        let t = self.clock.now;
        let m = self.intents.entry(i).or_default();
        if !std::mem::take(&mut m.seeking) {
            return false;
        }
        if cancel || !self.can_labour_here(i) {
            return false;
        }
        let paid = self.job_open();
        if paid {
            let mut plan = self.planning.plans.remove(&i).unwrap_or_default();
            self.pay_labour(i, &mut plan);
            self.planning.plans.insert(i, plan);
        }
        let interval = self.job_interval();
        let m = self.intents.get_mut(&i).unwrap();
        m.retry_job = (t / interval + 1) * interval;
        m.previous = if paid {
            "Market shift paid one coin"
        } else {
            "No market job on arrival"
        }
        .into();
        m.strategy = if paid {
            "Work at market"
        } else {
            "Rest before trying again"
        }
        .into();
        m.review = "Reassess needs before another shift".into();
        let delay = if paid { 55 } else { 25 };
        self.schedule_task(
            i,
            if paid {
                "market labour"
            } else {
                "taking a break"
            },
            delay,
        );
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn third_delay_prompts_a_trip_and_closed_offer_pays_nothing() {
        let mut w = World::new(7, 50);
        w.stage(true);
        w.enable_field();
        w.people[1].fatigue = 0;
        w.clock.cancel(1);
        assert!(!w.delay_shift(1));
        assert!(!w.delay_shift(1));
        assert!(w.delay_shift(1));
        assert_eq!(w.people[1].destination, Some(0));
        w.place(1, 0);
        let mut open = w.clone();
        let coins = w.people[1].coins;
        w.planning.market.last_job = Some((w.clock.now, 2));
        assert!(w.resolve_bid(1, false));
        assert_eq!(w.people[1].coins, coins);
        assert!(open.resolve_bid(1, false));
        assert_eq!(open.people[1].coins, coins + 1);
        assert!(!open.resolve_bid(1, false));
    }
}

impl World {
    // A memory of the workshop applies to that work site. Shock, a visible
    // threat and an obstructed market still rule out taking a market shift.
    pub(crate) fn personal_danger(&self, i: Id) -> bool {
        let t = self.clock.now;
        self.situations.get(&i).is_some_and(|s| {
            s.pending.is_some()
                || s.shock_until > t
                || s.threat.is_some_and(|(j, end)| end > t && self.local(i, j))
        }) || self.people[i].beliefs.iter().any(|m| {
            m.via == "sight"
                && m.confidence >= 80
                && t - m.at < 7 * DAY
                && m.suspect.is_some_and(|j| j != i && self.local(i, j))
        })
    }
    pub fn can_labour_here(&self, i: Id) -> bool {
        let p = &self.people[i];
        p.health > 0
            && p.site == 0
            && p.destination.is_none()
            && !self.personal_danger(i)
            && !self
                .bodies
                .iter()
                .any(|b| b.site == 0 && !b.cleared && (!b.hidden || b.found_at.is_some()))
    }
    pub(crate) fn seek_safe_wage(&mut self, i: Id) -> bool {
        let t = self.clock.now;
        let p = &self.people[i];
        let broke = self.living() && p.coins == 0;
        if self.planning.market.disable_safe_wage
            || p.hunger < if broke { 70 } else { 95 }
            || p.fatigue >= 120
            || p.inventory[0] > 0
            || (!broke && self.work_block(i).is_none())
            || self.personal_danger(i)
        {
            return false;
        }
        let m = self.intents.entry(i).or_default();
        if m.retry_job > t || p.coins >= m.budget.max(1) {
            return false;
        }
        m.explain(
            t,
            "Food",
            "Critical",
            "Pay for a meal",
            "Ask for market work",
            if broke {
                "No coins for the next meal"
            } else {
                "Usual work is unsafe"
            },
            "Check local safety and wages",
        );
        m.seeking = true;
        m.replans += 1;
        m.retry_job = t + 60;
        if p.site == 0 {
            return self.resolve_bid(i, false);
        }
        let d = self.travel(i, 0);
        self.clock.add(t + d, i);
        true
    }
}

#[cfg(test)]
mod refuge {
    use super::*;
    #[test]
    fn shock_or_a_local_threat_still_blocks_a_market_shift() {
        let mut w = World::new(3, 50);
        w.enable_field();
        w.place(1, 0);
        w.place(2, 0);
        assert!(w.can_labour_here(1));
        w.situations.entry(1).or_default().shock_until = w.clock.now + 5;
        assert!(!w.can_labour_here(1));
        w.clock.now += 6;
        assert!(w.threaten(2, 1));
        assert!(!w.can_labour_here(1));
    }
}
