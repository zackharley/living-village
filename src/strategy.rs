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
        if cancel || self.people[i].site != 0 || self.work_block(i).is_some() {
            return false;
        }
        let paid = self.job_open();
        if paid {
            let mut plan = self.planning.plans.remove(&i).unwrap_or_default();
            self.pay_labour(i, &mut plan);
            self.planning.plans.insert(i, plan);
        }
        let m = self.intents.get_mut(&i).unwrap();
        m.retry_job = (t / 360 + 1) * 360;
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
