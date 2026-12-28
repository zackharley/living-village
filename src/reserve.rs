//! Planning uses a remembered quote. Settlement observes the actual stall.
use super::*;
impl Intent {
    pub(crate) fn forecast_need(&mut self, p: &Person, t: u64) {
        self.budget = if t.saturating_sub(self.quoted) < 360 {
            self.price.max(1)
        } else {
            1
        };
        self.meal_due = t + (95 - p.hunger).max(0) as u64 * 10;
        self.saving = p.inventory[0] == 0 && p.coins < self.budget && self.meal_due <= t + 480;
        self.provision = p.inventory[0] == 0
            && p.coins >= 2 * self.budget
            && self.meal_due <= t + 300 + (100 - p.traits[8]) as u64 * 2
            && t >= self.retry_food
            && p.hunger < 75;
    }
}
impl World {
    pub(crate) fn reserve(&mut self, i: Id) -> bool {
        let t = self.clock.now;
        let price = self.price(0);
        let p = &self.people[i];
        if p.site != 0 || p.destination.is_some() || p.health <= 0 {
            return false;
        }
        let can = p.inventory[0] == 0 && p.coins >= price * 2;
        let bought = can && self.buy(i, 0);
        let m = self.intents.entry(i).or_default();
        m.price = price;
        m.quoted = t;
        m.provision = false;
        if bought {
            m.stored += 1;
        } else {
            m.retry_food = t + 60;
        }
        self.schedule_task(
            i,
            if bought {
                "packing bread"
            } else {
                "checking the stall"
            },
            5,
        );
        bought
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn price_change_protects_the_next_meal() {
        let mut w = World::new(1, 50);
        w.enable_field();
        w.place(1, 0);
        w.people[1].inventory[0] = 0;
        w.people[1].coins = 2;
        w.stock[0] = 1;
        assert!(!w.reserve(1));
        assert_eq!(w.stock[0], 1);
        w.people[1].coins = 6;
        assert!(w.reserve(1));
        assert_eq!(w.people[1].coins, 3);
        assert_eq!(w.people[1].inventory[0], 1);
        assert!(!w.reserve(1));
    }
    #[test]
    fn private_estimate_expires() {
        let mut w = World::new(1, 50);
        let p = &mut w.people[1];
        p.hunger = 65;
        p.inventory[0] = 0;
        p.coins = 2;
        let mut m = Intent {
            price: 3,
            quoted: 100,
            ..Default::default()
        };
        m.forecast_need(p, 200);
        assert!(m.saving && !m.provision);
        m.forecast_need(p, 460);
        assert!(!m.saving && m.provision);
    }
}
