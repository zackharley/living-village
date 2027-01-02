//! An explicit request can prompt a neighbour to give up a personal reserve.
//! The donor only receives the request, never the applicant's private state.
use super::*;
impl Person {
    fn willing(&self, other: Id) -> bool {
        let Some(link) = self.ties.iter().find(|t| t.other == other) else {
            return false;
        };
        let duty = link.obligation + self.traits[5] / 2;
        let sympathy = link.affection + self.traits[2] / 2;
        let cost = self.hunger + self.traits[7] / 3 + link.resentment;
        link.trust >= 40
            && duty + sympathy >= 95 + cost
            && self.inventory[0] > 0
            && self.hunger < 75
            && self.activity != "sleep"
    }
}
impl World {
    pub(crate) fn share(&mut self, from: Id, to: Id) -> bool {
        if from == 0
            || to == 0
            || from == to
            || !self.local(from, to)
            || !self.people[from].willing(to)
            || self.work_block(from).is_some()
            || self
                .intents
                .get(&from)
                .is_some_and(|m| m.give_after > self.clock.now)
            || self.people[to].inventory[0] > 0
            || self.people[to].hunger < 80
        {
            return false;
        }
        if let Some(c) = self.avoid(from, to) {
            self.record(from, Some(to), "withheld bread", &[c]);
            return false;
        }
        if !self.ledger.between(
            self.clock.now,
            economy::Reason::Gift,
            &mut self.people,
            from,
            to,
            economy::Asset::Good(0),
            1,
            None,
        ) {
            return false;
        }
        let tie = self.people[to].tie(from);
        tie.trust = (tie.trust + 5).min(100);
        tie.obligation = (tie.obligation + 10).min(100);
        let t = self.clock.now;
        let giver = self.intents.entry(from).or_default();
        giver.give_after = t + DAY;
        giver.social = format!(
            "Shared a loaf with {} out of loyalty or sympathy",
            self.people[to].name
        );
        let receiver = self.intents.entry(to).or_default();
        receiver.social = format!("Received bread from {}", self.people[from].name);
        receiver.help += 1;
        self.record(from, Some(to), "shared bread", &[]);
        true
    }
    pub(crate) fn ask_food(&mut self, i: Id) -> bool {
        let p = &self.people[i];
        let t = self.clock.now;
        let Some(m) = self.intents.get(&i) else {
            return false;
        };
        if p.hunger < 80 + p.traits[7] / 5
            || p.inventory[0] > 0
            || p.destination.is_some()
            || t < m.ask_after
            || p.fatigue >= 120
            || self.work_block(i).is_some()
            || (t >= m.retry_food && p.coins >= m.budget.max(1))
        {
            return false;
        }
        let Some(j) = p
            .ties
            .iter()
            .filter(|tie| {
                tie.other != 0
                    && tie.trust >= 50
                    && self.local(i, tie.other)
                    && self.people[tie.other].activity != "sleep"
            })
            .max_by_key(|tie| tie.trust + tie.affection)
            .map(|tie| tie.other)
        else {
            return false;
        };
        let result = self.share(j, i);
        let m = self.intents.get_mut(&i).unwrap();
        m.ask_after = t + 180;
        m.requests += 1;
        if !result {
            m.social = format!("{} declined a request for bread", self.people[j].name);
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_acquaintances_do_not_erase_duties() {
        let mut w = World::new(7, 50);
        w.enable_field();
        let p = &mut w.people[1];
        p.ties.clear();
        p.tie(2).obligation = 80;
        for j in 3..50 {
            p.tie(j);
        }
        assert_eq!(p.ties.len(), 24);
        assert!(p.ties.iter().any(|t| t.other == 2 && t.obligation == 80));
    }

    fn pair() -> World {
        let mut w = World::new(7, 50);
        w.enable_field();
        for i in [1, 2] {
            w.place(i, 0);
            w.people[i].activity = "visit".into();
        }
        let p = &mut w.people[1];
        p.inventory[0] = 1;
        p.hunger = 25;
        p.traits = [0; 11];
        let l = p.tie(2);
        l.trust = 80;
        l.affection = 45;
        l.obligation = 80;
        l.resentment = 0;
        w.people[2].inventory[0] = 0;
        w.people[2].hunger = 110;
        w
    }
    #[test]
    fn a_pledge_can_outweigh_holding_a_spare() {
        let mut w = pair();
        let mut stranger = w.clone();
        stranger.people[1].tie(2).obligation = 0;
        assert!(!stranger.share(1, 2));
        assert!(w.share(1, 2));
        assert!(!w.share(1, 2));
        assert_eq!((w.people[1].inventory[0], w.people[2].inventory[0]), (0, 1));
    }
    #[test]
    fn refusal_depends_on_values_and_location() {
        let mut w = pair();
        w.people[1].traits[7] = 90;
        assert!(!w.share(1, 2));
        w.people[1].traits[2] = 90;
        assert!(w.people[1].willing(2));
        w.place(2, 2);
        assert!(!w.share(1, 2));
    }
}
