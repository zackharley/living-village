use super::*;
// A task occupies the actor's existing calendar ticket. Interruptions replace
// that ticket and its activity, so an abandoned preparation cannot pay a wage.
impl World {
    pub(crate) fn task_delay(&self, i: Id) -> u64 {
        let j = draw(self.seed, self.clock.now, i, 502);
        match self.people[i].activity.as_str() {
            "eat" => 8 + j % 11,
            "no food" | "waiting for bench" | "waiting for work" => 6 + j % 10,
            "work" | "market labour" => 50 + j % 36,
            "sleep" => self.rest_minutes(i),
            "report" => 4 + j % 6,
            _ => 12 + j % 19,
        }
    }
    pub(crate) fn schedule_task(&mut self, i: Id, name: &str, minutes: u64) {
        self.people[i].activity = name.into();
        self.clock.add(self.clock.now + minutes, i);
    }
    pub(crate) fn update_needs(&mut self, i: Id) {
        let last = self
            .needs_at
            .insert(i, self.clock.now)
            .unwrap_or(self.clock.now);
        let units = (self.clock.now - last) / 10;
        self.needs_at.insert(i, last + units * 10);
        let p = &mut self.people[i];
        p.hunger = (p.hunger + units as i32).min(150);
        let rate = if p.activity == "sleep" { -3 } else { 1 };
        p.fatigue = (p.fatigue + rate * units as i32).clamp(0, 150);
        let recovery = ((last + units * 10) / 40 - last / 40) as i32;
        for x in &mut p.emotions {
            *x = (*x - recovery).max(0);
        }
    }
    pub(crate) fn prepare(&mut self, i: Id, a: usize) -> bool {
        let job = match a {
            1 => "preparing meal",
            2 => "gathering materials",
            3 => "looking for company",
            _ => return false,
        };
        let duration = 2 + draw(self.seed, self.clock.now, i, 503) % 4;
        self.schedule_task(i, job, duration);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_updates_preserve_recovery() {
        let mut w = World::new(7, 50);
        w.enable_field();
        w.people[1].emotions[4] = 83;
        w.people[1].inventory[0] = 0;
        w.people[1].hunger = 146;
        let mut split = w.clone();
        w.clock.now += 40;
        w.update_needs(1);
        for _ in 0..4 {
            split.clock.now += 10;
            split.update_needs(1);
        }
        let a = &w.people[1];
        let b = &split.people[1];
        assert_eq!((a.hunger, b.hunger), (150, 150));
        assert_eq!((a.emotions[4], b.emotions[4]), (82, 82));
        assert!(a.evaluate(12, false, 0)[1] > 300);
        assert_eq!(b.evaluate(12, false, 0), a.evaluate(12, false, 0));
    }

    fn prepared() -> World {
        let mut w = World::new(7, 50);
        w.stage(true);
        w.enable_field();
        w.clock.cancel(1);
        w.finish_plane(1);
        w.people[1].plan = 2;
        assert!(w.prepare(1, 2));
        w
    }
    #[test]
    fn interruption_cancels_pending_work() {
        let mut a = prepared();
        let mut b = a.clone();
        assert!(a.threaten(0, 1));
        a.advance(6);
        b.advance(6);
        assert_eq!(a.output[1], 0);
        assert_eq!(b.output[1], 2);
        assert_ne!(a.people[1].activity, "work");
    }
    #[test]
    fn stolen_equipment_is_rechecked() {
        let mut a = prepared();
        assert!(a.pick_plane(0));
        a.advance(6);
        assert_eq!(a.output[1], 0);
        assert_ne!(a.people[1].activity, "work");
    }
}

impl World {
    /// Authoritative day zero. Advancing this world is the only warm-up.
    pub fn playable(seed: u64, board_price: u32) -> Self {
        Self::with_ownership(seed, board_price, town::Ownership::Communal, true)
    }
    pub fn with_ownership(
        seed: u64,
        board_price: u32,
        ownership: town::Ownership,
        sponsor: bool,
    ) -> Self {
        let mut w = Self::with_services(seed, board_price, ServicePolicy::default());
        w.initialize_ownership(ownership, sponsor);
        w
    }
    pub fn with_services(seed: u64, board_price: u32, policy: ServicePolicy) -> Self {
        let mut w = Self::with_finances(seed, board_price, Funding::Target);
        w.services = Some(LocalServices::new(policy, w.people.len()));
        w
    }
    pub fn with_finances(seed: u64, board_price: u32, policy: Funding) -> Self {
        let mut w = Self::new(seed, 50);
        w.enable_field();
        w.place(0, 1);
        w.body = Some([-7.55, -1.05]);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.ledger.enable();
        w.open_live_town(board_price);
        w.start_finances(policy);
        w
    }

    /// Reproduce pre-M112 datasets and test fixtures only.
    #[doc(hidden)]
    pub fn archived_opening(seed: u64, control: bool) -> Self {
        let mut w = World::new(seed, 50);
        for p in &mut w.people {
            p.remember_duties = true;
        }
        w.advance(179 * DAY + 600);
        w.enable_field();
        w.advance(DAY);
        if control {
            w.scenario("control");
            w.body = Some([-7.55, -1.05]);
        }
        w
    }
}
