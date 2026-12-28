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
            "sleep" => 150 + j % 100,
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
        p.fatigue = (p.fatigue + units as i32).min(150);
        for x in &mut p.emotions {
            *x = (*x - units as i32 / 4).max(0);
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
