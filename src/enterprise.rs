//! Public market quotes and private accounts. Goods stay in the physical
//! market / delivery stores, never duplicated in the money ledger.
use super::*;
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub enum Owner {
    #[default]
    Village,
    Family(Id),
    Individual(Id),
}
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub enum Status {
    #[default]
    Trading,
    Paused,
    Insolvent,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Office {
    pub owner: Owner,
    pub manager: Option<Id>,
    pub product: Id,
    pub status: Status,
    pub closures: u64,
    pub failures: u64,
    pub restarts: u64,
    pub rejected: u64,
    pub purchases: u64,
    pub reserve: i64,
    pub competition: bool,
    pub solvency: bool,
    last_review: u64,
    baseline: [i64; 3],
    // Manager's last settled trading day. One observation replaces the previous one.
    memory: Option<(u64, i64, i64, i64)>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Enterprise {
    pub till: i64,
    pub capital: i64,
    pub sales: i64,
    pub inputs: i64,
    pub payroll: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub office: Option<Office>,
}
impl Enterprise {
    pub fn check(&self) {
        assert!(self.till >= 0);
        assert_eq!(
            self.till,
            self.capital + self.sales - self.inputs - self.payroll
        );
    }
    fn credit(&mut self, n: i64) {
        self.till += n;
        self.sales += n;
    }
    fn spend(&mut self, materials: i64, wages: i64) {
        assert!(materials >= 0 && wages >= 0 && materials + wages <= self.till);
        self.till -= materials + wages;
        if materials > 0 {
            if let Some(o) = &mut self.office {
                o.purchases += 1;
            }
        }
        self.inputs += materials;
        self.payroll += wages;
    }
    fn review(&mut self, t: u64, output: i64, held: i64, minimum_input: i64) {
        let Some(o) = &mut self.office else { return };
        if t - o.last_review < DAY {
            return;
        }
        let [sales, pay, made] = o.baseline;
        let units = output - made;
        if units > 0 {
            o.memory = Some((t, self.sales - sales, self.payroll - pay, units));
        }
        o.baseline = [self.sales, self.payroll, output];
        o.last_review = t;
        if !o.solvency {
            return;
        }
        // Two coins fund a normal shift. Obligations signed earlier stay protected.
        let old = o.status;
        o.status = if self.till >= 2 + o.reserve + minimum_input {
            Status::Trading
        } else if held > 0 || old == Status::Trading {
            Status::Paused
        } else {
            Status::Insolvent
        };
        if old != o.status {
            match o.status {
                Status::Trading => o.restarts += 1,
                Status::Paused => o.closures += 1,
                Status::Insolvent => o.failures += 1,
            }
        }
    }
}
impl World {
    pub fn enterprise(&self, g: Id) -> Option<&Enterprise> {
        let b = self.bakery()?;
        match g {
            0 => Some(&b.accounts),
            1 => b.workshop.as_ref(),
            _ => None,
        }
    }
    fn firm_mut(&mut self, g: Id) -> &mut Enterprise {
        let b = self.bakery_mut();
        match g {
            0 => &mut b.accounts,
            1 => b.workshop.as_mut().unwrap(),
            _ => unreachable!(),
        }
    }
    pub fn start_firms(&mut self, competition: bool, solvency: bool) {
        assert!(self.bakery().is_some() && self.enterprise(1).is_none());
        let capital = (self.treasury / 4).clamp(0, 600);
        assert!(self.found_workshop(Owner::Village, capital, competition, solvency));
    }
    pub fn found_workshop(
        &mut self,
        owner: Owner,
        capital: i64,
        competition: bool,
        solvency: bool,
    ) -> bool {
        if self.bakery().is_none() || self.enterprise(1).is_some() || capital < 0 {
            return false;
        }
        if !self.invest_from(owner, capital) {
            return false;
        }
        self.bakery_mut().workshop = Some(Enterprise {
            till: capital,
            capital,
            ..Default::default()
        });
        for g in 0..2 {
            let manager = (1..self.people.len())
                .find(|&i| self.people[i].job == g && self.people[i].health > 0);
            let mut office = Office {
                owner: if g == 0 { Owner::Village } else { owner },
                product: g,
                manager,
                competition,
                solvency,
                last_review: self.clock.now,
                reserve: if solvency { 2 } else { 0 },
                ..Default::default()
            };
            let output = self.output[g] as i64;
            let f = self.firm_mut(g);
            office.baseline = [f.sales, f.payroll, output];
            f.office = Some(office);
        }
        true
    }
    fn invest_from(&mut self, owner: Owner, n: i64) -> bool {
        match owner {
            Owner::Village => {
                if self.treasury < n {
                    return false;
                }
                self.treasury -= n;
            }
            Owner::Family(i) | Owner::Individual(i) => {
                if matches!(owner, Owner::Family(_))
                    && self.society.as_ref().and_then(|s| s.families.get(i)) != Some(&House::Head)
                {
                    return false;
                }
                let Some(p) = self.people.get_mut(i) else {
                    return false;
                };
                if p.health == 0 || p.coins < n {
                    return false;
                }
                p.coins -= n;
            }
        }
        true
    }
    pub fn recapitalize(&mut self, g: Id, owner: Owner, n: i64) -> bool {
        let Some(o) = self.enterprise(g).and_then(|f| f.office.as_ref()) else {
            return false;
        };
        if n <= 0 || owner != o.owner {
            return false;
        }
        if !self.invest_from(owner, n) {
            return false;
        }
        let f = self.firm_mut(g);
        f.till += n;
        f.capital += n;
        true
    }
    pub(crate) fn review_firms(&mut self) {
        if self.enterprise(1).is_none() {
            return;
        }
        for g in 0..2 {
            let t = self.clock.now;
            let o = self.enterprise(g).unwrap().office.as_ref().unwrap();
            if t - o.last_review < DAY {
                continue;
            }
            let replace = o.manager.is_none_or(|i| self.people[i].health == 0);
            if replace {
                let next = (1..self.people.len())
                    .find(|&i| self.people[i].job == g && self.people[i].health > 0);
                let o = self.firm_mut(g).office.as_mut().unwrap();
                o.manager = next;
                o.memory = None;
            }
            let held = self.obligations(g);
            let output = self.output[g] as i64;
            let minimum_input = if g == 1 {
                1
            } else {
                let s = self.society.as_ref().unwrap();
                i64::from(s.wood_waiting == 0) + i64::from(s.flour_waiting == 0)
            };
            self.firm_mut(g).review(t, output, held, minimum_input);
        }
    }
    pub(crate) fn available(&self, g: Id) -> i64 {
        let Some(f) = self.enterprise(g) else {
            return 0;
        };
        let free = f.till - self.obligations(g);
        match &f.office {
            Some(o) if o.status != Status::Trading => 0,
            Some(o) => (free - o.reserve).max(0),
            None => free,
        }
    }
    pub(crate) fn firm_sale(&mut self, g: Id, n: i64) {
        if let Some(a) = &mut self.town {
            if a.sale(g, n) {
                self.treasury -= n;
            }
            return;
        }
        if self.enterprise(g).is_some() {
            self.treasury -= n;
            self.firm_mut(g).credit(n)
        }
    }
    pub(crate) fn firm_cost(&mut self, g: Id, materials: i64, pay: i64) {
        if self.enterprise(g).is_some() {
            self.firm_mut(g).spend(materials, pay);
            self.treasury += materials + pay
        }
    }
    // Expected cash per batch minus labour and all other inputs. Use the
    // standing buyer quote for one guaranteed sale and observed sell-through
    // for the rest. The bid is a ceiling, not the settlement price.
    pub fn timber_offer(&self, g: Id) -> i64 {
        let Some(o) = self.enterprise(g).and_then(|f| f.office.as_ref()) else {
            return 0;
        };
        if g == 0 && self.society.as_ref().unwrap().wood_waiting >= 32 {
            return 0;
        }
        let cash = self.available(g);
        if cash < 3 {
            return 0;
        }
        if !o.competition {
            return cash - 2;
        }
        let t = self.clock.now;
        let quote = self
            .boundary
            .as_ref()
            .and_then(|b| b.buyers[g])
            .map_or(1, |mut b| b.accept(t, 1) * i64::from(b.price));
        let quantity = if g == 0 {
            14
        } else {
            i64::from(self.production.as_ref().unwrap().recipes[GOODS[g]].quantity)
        };
        let other = if g == 0 { self.input_quote(4) } else { 0 };
        let stock = self.stock[g];
        let local = if stock < self.people.len() as i64 {
            self.price(g)
        } else {
            0
        };
        let forecast = quote + (quantity - 1) * local;
        let (revenue, wages) = match o.memory {
            Some((at, received, pay, units)) => {
                let actual = received * quantity / units;
                match recall(t - at, false) {
                    Recall::Clear => (actual.max(forecast), (pay * quantity / units).max(2)),
                    Recall::Gist => ((actual + forecast) / 2, 2),
                    Recall::Missing => (forecast, 2),
                }
            }
            None => (forecast, 2),
        };
        (revenue - wages - other).clamp(0, (cash - wages - other).max(0))
    }
    pub(crate) fn timber_price(&self, g: Id) -> Option<i64> {
        let ask = self.input_quote(7);
        let bid = self.timber_offer(g);
        if bid < ask {
            return None;
        }
        let o = self.enterprise(g)?.office.as_ref()?;
        if !o.competition || self.stock[7] >= 10 {
            return Some(ask);
        }
        let other = 1 - g;
        let rival = if other == 0 && self.society.as_ref()?.wood_waiting >= 32 {
            0
        } else {
            self.timber_offer(other)
        };
        if rival > bid {
            return None;
        }
        Some(ask.max(rival))
    }
    pub(crate) fn board_order(&mut self) -> bool {
        if self.enterprise(1).is_none() {
            return true;
        }
        if self.stock[7] <= 0 {
            return true;
        }
        if self.timber_price(1).is_some() {
            return true;
        }
        self.firm_mut(1).office.as_mut().unwrap().rejected += 1;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn village() -> World {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.boundary = Some(Box::default());
        w.productive();
        w.livelihoods();
        w.enable_skills(Mode::Combined);
        w.open_bakery();
        w
    }
    #[test]
    fn private_owner_only_and_no_double_funding() {
        let mut w = village();
        let before = w.accounts();
        let wallet = w.people[1].coins;
        assert!(!w.found_workshop(Owner::Individual(1), wallet + 1, true, true));
        assert!(w.found_workshop(Owner::Individual(1), 0, true, true));
        assert!(!w.found_workshop(Owner::Village, 100, true, true));
        assert!(!w.recapitalize(1, Owner::Village, 1));
        assert!(!w.recapitalize(1, Owner::Individual(1), -1));
        w.people[1].coins += 5;
        w.treasury -= 5;
        assert!(w.recapitalize(1, Owner::Individual(1), 5));
        assert_eq!(w.accounts(), before);
    }
    #[test]
    fn either_firm_can_win_and_cannot_spend_a_rivals_cash() {
        let mut w = village();
        w.start_firms(true, true);
        w.stock[7] = 1;
        w.stock[1] = 500;
        w.stock[0] = 0;
        w.society.as_mut().unwrap().wood_waiting = 0;
        assert_eq!(w.timber_price(0), Some(3));
        assert_eq!(w.timber_price(1), None);
        w.boundary.as_mut().unwrap().buyers[1] = Some(Offer::new(None, 60, DAY, 0, None));
        assert_eq!(w.timber_price(1), Some(w.timber_offer(0)));
        assert_eq!(w.timber_price(0), None);
        let before = w.accounts();
        assert_eq!(w.purchase_input(7, 1), 0);
        assert_eq!(w.accounts(), before);
    }
    #[test]
    fn forgotten_sale_does_not_support_a_bid() {
        let mut w = village();
        w.start_firms(true, true);
        w.stock[1] = 500;
        let t = w.clock.now;
        w.firm_mut(1).office.as_mut().unwrap().memory = Some((t, 20, 2, 2));
        let high = w.timber_offer(1);
        w.clock.now += 2 * DAY;
        let faded = w.timber_offer(1);
        w.clock.now += 4 * DAY;
        assert!(high > faded && faded > w.timber_offer(1));
        assert_eq!(w.timber_offer(1), 0);
    }
    #[test]
    fn no_bailout_and_replay_after_failure() {
        let mut w = village();
        assert!(w.found_workshop(Owner::Village, 0, true, true));
        w.advance(3 * DAY);
        assert_eq!(
            w.enterprise(1).unwrap().office.as_ref().unwrap().status,
            Status::Insolvent
        );
        let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for state in [&mut w, &mut copy] {
            let before = state.accounts();
            assert!(state.recapitalize(1, Owner::Village, 100));
            assert_eq!(state.accounts(), before);
            state.advance(2 * DAY);
            let f = state.enterprise(1).unwrap();
            f.check();
            assert_eq!(f.office.as_ref().unwrap().restarts, 1);
        }
        assert_eq!(w.accounts(), copy.accounts());
    }
    #[test]
    fn unsold_stock_and_paid_work_respect_the_same_ledger() {
        let mut w = village();
        w.start_firms(false, true);
        let before = w.accounts();
        w.firm_cost(1, 3, 2);
        w.firm_sale(1, 1);
        w.enterprise(1).unwrap().check();
        assert_eq!(w.enterprise(1).unwrap().till, 596);
        assert_eq!(w.accounts(), before);
    }
}
