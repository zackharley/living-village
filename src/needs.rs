//! Private priorities in playable sessions. No global offers enter deliberation.
use super::*;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Intent {
    pub ask_after: u64,
    pub give_after: u64,
    pub social: String,
    pub requests: u64,
    pub help: u64,
    pub quoted: u64,
    pub budget: i64,
    pub meal_due: u64,
    pub provision: bool,
    pub saving: bool,
    pub stored: u64,
    pub failures: u8,
    pub replans: u64,
    pub seeking: bool,
    pub retry_job: u64,
    pub previous: String,
    pub at: u64,
    pub need: String,
    pub urgency: String,
    pub goal: String,
    pub strategy: String,
    pub reason: String,
    pub review: String,
    pub retry_food: u64,
    pub price: i64,
}
impl Intent {
    pub fn explain(
        &mut self,
        t: u64,
        need: &str,
        urgency: &str,
        goal: &str,
        strategy: &str,
        reason: &str,
        review: &str,
    ) {
        self.at = t;
        need.clone_into(&mut self.need);
        urgency.clone_into(&mut self.urgency);
        goal.clone_into(&mut self.goal);
        strategy.clone_into(&mut self.strategy);
        reason.clone_into(&mut self.reason);
        review.clone_into(&mut self.review);
    }
    fn ready(&self, p: &Person, t: u64) -> bool {
        p.inventory[0] > 0
            || (t >= self.retry_food
                && p.coins
                    >= if t.saturating_sub(self.quoted) < 360 {
                        self.price.max(1)
                    } else {
                        1
                    })
    }
    pub(crate) fn interrupt(&self, p: &Person, t: u64) -> bool {
        (p.hunger >= 95 && self.ready(p, t) && p.plan != 1)
            || (p.fatigue >= 120 && p.plan != 0 && !(p.hunger >= 95 && self.ready(p, t)))
    }
    pub(crate) fn choose(&mut self, p: &mut Person, t: u64, blocked: bool) -> usize {
        self.forecast_need(p, t);
        let night = !(6..22).contains(&(t % DAY / 60));
        let ready = self.ready(p, t);
        let urgent = p.hunger >= 95;
        let tired = p.fatigue >= 120;
        p.goals[0] = if night && p.fatigue >= 15 {
            180 + p.fatigue
        } else {
            p.fatigue / 2
        };
        p.goals[1] = if ready { p.hunger * 2 } else { -1 };
        let a = if urgent && ready {
            1
        } else if tired || (night && p.fatigue >= 15) {
            0
        } else if self.provision {
            1
        } else if (urgent || self.saving) && !blocked {
            2
        } else {
            (0..6)
                .filter(|&k| {
                    (k != 2 || !blocked)
                        && (k != 0 || p.fatigue >= 85)
                        && (k != 1 || (ready && p.hunger >= 50))
                })
                .max_by_key(|&k| p.goals[k])
                .unwrap()
        };
        let (need, goal, how, why, review) = match a {
            0 => (
                "Rest",
                "Recover strength",
                "Sleep at home",
                if tired {
                    "Exhausted"
                } else if night {
                    "Nightfall and fatigue"
                } else {
                    "Tired"
                },
                "Wake at dawn or when rested",
            ),
            1 if self.provision => (
                "Security",
                "Keep bread for later",
                "Buy one spare loaf",
                "A meal is due within six hours",
                "Recheck price and keep a meal budget",
            ),
            1 => (
                "Food",
                "Eat a meal",
                if p.inventory[0] > 0 {
                    "Eat carried bread"
                } else {
                    "Try the bread stall"
                },
                if urgent { "Severe hunger" } else { "Hungry" },
                "Check price and stock on arrival",
            ),
            2 if urgent => (
                "Food",
                "Obtain a meal",
                "Earn a wage",
                "No bread or reliable offer",
                "Recheck after payment or delay",
            ),
            2 if self.saving => (
                "Security",
                "Save for food",
                "Earn a wage",
                "Short of the estimated price",
                "Review after wages arrive",
            ),
            2 => (
                "Livelihood",
                "Earn income",
                "Work a shift",
                "Trade and working hours",
                "Recheck after payment or delay",
            ),
            3 => (
                "Belonging",
                "Find company",
                "Visit neighbours",
                "Time for company",
                "Recheck after a visit",
            ),
            4 => (
                "Duty",
                "Report a death",
                "Visit the hall",
                "Unreported testimony",
                "Check the report",
            ),
            _ => (
                "Safety",
                "Investigate a threat",
                "Seek information",
                "Memory of danger",
                "Recheck new evidence",
            ),
        };
        self.explain(
            t,
            need,
            if (urgent && a != 0) || tired {
                "Critical"
            } else {
                "Routine"
            },
            goal,
            how,
            why,
            review,
        );
        a
    }
}
impl World {
    pub(crate) fn rest_minutes(&self, i: Id) -> u64 {
        let t = self.clock.now;
        let p = &self.people[i];
        let dawn = (DAY + 360 - t % DAY) % DAY;
        let limit = if dawn > 0 && dawn <= 480 { dawn } else { 480 };
        let hunger = if p.hunger < 95 {
            ((95 - p.hunger) * 10) as u64
        } else {
            480
        };
        limit
            .min(hunger)
            .min(((p.fatigue as u64 + 2) / 3 * 10).max(10))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wages_restore_food_priority_even_under_stress() {
        let mut w = World::new(1, 50);
        let p = &mut w.people[1];
        let mut mind = Intent::default();
        p.hunger = 150;
        p.fatigue = 50;
        p.coins = 0;
        p.inventory[0] = 0;
        p.emotions[4] = 90;
        assert_eq!(mind.choose(p, 720, false), 2);
        assert_eq!(mind.need, "Food");
        p.coins = 1;
        assert_eq!(mind.choose(p, 720, false), 1);
    }
    #[test]
    fn dawn_caps_sleep_and_sleep_reduces_fatigue() {
        let mut w = World::new(7, 50);
        w.clock.now = 330;
        w.enable_field();
        w.people[1].activity = "sleep".into();
        w.people[1].fatigue = 90;
        w.people[1].hunger = 20;
        assert_eq!(w.rest_minutes(1), 30);
        w.clock.now += 30;
        w.update_needs(1);
        assert_eq!(w.people[1].fatigue, 81);
    }
}
