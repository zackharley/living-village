//! Family food budgets. Only the payment path can inspect shared cash remotely.
use super::*;
use economy::{Entity::*, Reason};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Funding {
    Individual,
    Pooled,
    Target,
    TargetWithoutExtraLoaf,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Finances {
    policy: Funding,
    cash: Vec<i64>,
    // Last personal observations. No notification when somebody else shops.
    pantry: Vec<Option<(u64, u32)>>,
    pub(crate) price: Vec<i64>,
}
impl Finances {
    pub fn balances(&self) -> &[i64] {
        &self.cash
    }
    pub(crate) fn account(&mut self, h: Id) -> &mut i64 {
        &mut self.cash[h]
    }
}
impl World {
    pub(crate) fn start_finances(&mut self, policy: Funding) {
        if policy == Funding::Individual {
            return;
        }
        self.finances = Some(Finances {
            policy,
            cash: vec![0; self.places.len()],
            pantry: vec![None; self.people.len()],
            price: vec![1; self.people.len()],
        });
    }
    pub fn member_home(&self, i: Id) -> Option<Id> {
        let p = self.people.get(i)?;
        self.finances.as_ref()?;
        (i != 0 && p.health > 0 && self.society.as_ref()?.families[i] != House::Lodger)
            .then_some(p.home)
    }
    pub fn food_funds(&self, i: Id) -> i64 {
        self.member_home(i)
            .map_or(0, |h| self.finances.as_ref().unwrap().cash[h])
    }
    pub(crate) fn contribute(&mut self, i: Id, earned: i64) {
        if let Some(s) = &mut self.services {
            s.earn(i, self.clock.now, earned);
        }
        let Some(h) = self.member_home(i) else { return };
        let size = (1..self.people.len())
            .filter(|&j| self.member_home(j) == Some(h))
            .count() as i64;
        let f = self.finances.as_mut().unwrap();
        // Standing authorization. Three days of one loaf per member, with
        // five personal coins protected. These are trial settings.
        let p = &mut self.people[i];
        let amount = match f.policy {
            Funding::Individual => 0,
            Funding::Pooled => earned,
            Funding::Target | Funding::TargetWithoutExtraLoaf => earned
                .min(p.coins - 5)
                .min(3 * size * f.price[i] - f.cash[h]),
        };
        if amount > 0 {
            self.ledger.cash(
                self.clock.now,
                Reason::Contribution,
                Resident(i),
                Household(h),
                amount,
                &mut p.coins,
                &mut f.cash[h],
            );
        }
    }
    pub fn leave_household(&mut self, i: Id) -> bool {
        if self.member_home(i).is_none() {
            return false;
        }
        self.society.as_mut().unwrap().families[i] = House::Lodger;
        self.close_membership(i);
        self.succeed_owner(i, false);
        true
    }
    pub(crate) fn close_membership(&mut self, i: Id) {
        if self.finances.is_none() || i == 0 {
            return;
        }
        let h = self.people[i].home;
        if (1..self.people.len()).any(|j| self.member_home(j) == Some(h)) {
            return;
        }
        // The last member takes the residual, into their estate on death.
        let cash = self.finances.as_mut().unwrap().account(h);
        self.ledger.cash(
            self.clock.now,
            Reason::Dissolution,
            Household(h),
            Resident(i),
            *cash,
            cash,
            &mut self.people[i].coins,
        );
    }
    pub(crate) fn provision(&mut self, i: Id) {
        let Some(h) = self.member_home(i) else { return };
        let p = &self.people[i];
        let t = self.clock.now;
        let s = self.society.as_ref().unwrap();
        let f = self.finances.as_mut().unwrap();
        if p.site == h {
            f.pantry[i] = Some((t, s.pantries[h]));
            return;
        }
        // One extra physical loaf per day after seeing an empty pantry.
        // Leave it in the bag so it can be eaten, stolen or inherited.
        if f.policy != Funding::TargetWithoutExtraLoaf
            && p.site == 0
            && p.hunger < 55
            && p.inventory[0] == 0
            && t >= s.purchased_at[i] + DAY
            && f.pantry[i].is_some_and(|(at, n)| n == 0 && t - at <= 2 * DAY)
            && self.buy(i, 0)
        {
            self.society.as_mut().unwrap().purchased_at[i] = t;
            self.record(i, None, "bought bread for home", &[]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Zach wants a food budget alongside private savings. Only wages above
    // the reserve may fill the shortfall. A failed checkout cannot release cash.
    #[test]
    fn family_can_buy_bread_but_cannot_cash_out_at_checkout() {
        let mut w = World::playable(53, 6);
        w.people[2].coins = 7;
        w.contribute(2, 7);
        assert_eq!((w.people[2].coins, w.food_funds(32)), (5, 2));
        w.place(32, 0);
        w.people[32].coins = 1;
        w.stock[0] = 1;
        assert_eq!(w.price(0), 3);
        w.people[32].inventory[0] = u32::MAX;
        let seq = w.ledger.sequence();
        assert!(!w.buy(32, 0));
        assert_eq!((w.food_funds(32), w.ledger.sequence()), (2, seq));
        w.people[32].inventory[0] = 0;
        assert!(w.buy(32, 0));
        assert_eq!(
            (
                w.people[32].coins,
                w.food_funds(2),
                w.people[32].inventory[0]
            ),
            (0, 0, 1)
        );
        w.people[2].coins = 100;
        w.contribute(2, 90);
        let n = (1..50)
            .filter(|&j| w.member_home(j) == w.member_home(2))
            .count() as i64;
        assert_eq!(w.food_funds(2), 3 * n);
        w.stock[1] = 100;
        assert!(!w.buy(32, 1));
    }
    // Membership, not the title of head, controls access. A surviving
    // relative keeps the purse. The last departure cannot strand funds.
    #[test]
    fn death_departure_and_reload_preserve_family_cash() {
        let mut w = World::playable(53, 6);
        let h = w.member_home(2).unwrap();
        w.people[2].coins = 10;
        w.contribute(2, 5);
        assert!(w.damage(None, 32, 1000));
        assert_eq!(w.food_funds(32), 0);
        let mut w: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert_eq!(w.food_funds(2), 5);
        for j in 1..50 {
            if j != 2 && w.member_home(j) == Some(h) {
                assert!(w.leave_household(j));
                w.place(j, 0);
                w.people[j].coins = 0;
                assert!(!w.buy(j, 0));
            }
        }
        assert!(w.leave_household(2));
        assert!(!w.leave_household(2));
        assert_eq!(w.people[2].coins, 10);
        assert_eq!(w.finances.unwrap().balances()[h], 0);
    }
}
