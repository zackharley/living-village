//! A local clearing account. Only prepaid, unperformed work remains on its books.
use super::*;
use economy::{Asset::Coin, Contract, Entity::*, Reason::*, Store::Outside, Terms, leg};
use std::collections::VecDeque;
const WEEK: u64 = 7 * DAY;
const TASK: &str = "local commission";

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct ServicePolicy {
    pub income_percent: u8,
    pub savings_percent: u8,
    pub imports_percent: u8,
    /// Six equal shares: clothing, shelter, household goods, care, recreation, transport.
    /// Switching a category to explicit simulation removes its share.
    pub abstract_categories: [bool; 6],
}
impl Default for ServicePolicy {
    fn default() -> Self {
        Self {
            income_percent: 60,
            savings_percent: 5,
            imports_percent: 25,
            abstract_categories: [true; 6],
        }
    }
}
impl ServicePolicy {
    fn budget(self, coins: i64, income: i64, price: i64) -> i64 {
        let free = (coins - 14 * price).max(0);
        let net = (income - 7 * price).max(0);
        let shares = self.abstract_categories.iter().filter(|&&on| on).count() as i128;
        // Cap demand before removing explicit categories. A single weekly
        // order cannot monopolize a worker for more than four hours.
        let cents = i128::from(net) * i128::from(self.income_percent)
            + i128::from(free) * i128::from(self.savings_percent);
        ((cents.min(400).min(i128::from(free) * 100) * shares) / 600) as i64
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
struct Income {
    week: u64,
    now: i64,
    last: i64,
    ordered: Option<u64>,
}
impl Income {
    fn roll(&mut self, week: u64) {
        if week != self.week {
            self.last = if week == self.week + 1 { self.now } else { 0 };
            self.now = 0;
            self.week = week;
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Order {
    buyer: Id,
    paid: i64,
    expires: u64,
    job: Option<(Id, u64, Contract<Terms>)>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct LocalServices {
    policy: ServicePolicy,
    income: Vec<Income>,
    orders: VecDeque<Order>,
    cash: i64,
    pub expired: u64,
    pub cancelled: u64,
}
impl LocalServices {
    pub(crate) fn new(policy: ServicePolicy, n: usize) -> Self {
        assert!(
            policy.income_percent <= 100
                && policy.savings_percent <= 100
                && policy.imports_percent < 100
        );
        Self {
            policy,
            income: vec![Income::default(); n],
            orders: VecDeque::new(),
            cash: 0,
            expired: 0,
            cancelled: 0,
        }
    }
    pub fn balance(&self) -> i64 {
        self.cash
    }
    pub fn pending(&self) -> usize {
        self.orders.len()
    }
    pub(crate) fn earn(&mut self, i: Id, t: u64, n: i64) {
        let a = &mut self.income[i];
        a.roll(t / WEEK);
        a.now += n;
    }
    pub(crate) fn check(&self, w: &World) {
        assert_eq!(self.cash, self.orders.iter().map(|o| o.paid).sum::<i64>());
        assert_eq!(self.income.len(), w.people.len());
        assert!(self.orders.len() <= w.people.len());
        for o in &self.orders {
            assert!(o.paid > 0 && w.people[o.buyer].health > 0);
            if let Some((i, _, _)) = o.job {
                assert!(i != o.buyer && w.people[i].health > 0);
            }
        }
    }
}
impl World {
    pub(crate) fn order_service(&mut self, i: Id) {
        let t = self.clock.now;
        let Some(s) = &mut self.services else { return };
        let p = &mut self.people[i];
        if i == 0
            || p.health <= 0
            || p.site != 0
            || p.destination.is_some()
            || p.hunger >= 69
            || self
                .ledger
                .outstanding()
                .any(|d| d.source.debtor == Resident(i))
            || s.orders.iter().any(|o| o.buyer == i)
        {
            return;
        }
        let a = &mut s.income[i];
        a.roll(t / WEEK);
        if a.ordered == Some(a.week) {
            return;
        }
        let n = s
            .policy
            .budget(p.coins, a.last, self.finances.as_ref().unwrap().price[i]);
        if n == 0 {
            return;
        }
        self.ledger.cash(
            t,
            ServiceOrder,
            Resident(i),
            Services,
            n,
            &mut p.coins,
            &mut s.cash,
        );
        a.ordered = Some(a.week);
        s.orders.push_back(Order {
            buyer: i,
            paid: n,
            expires: t + 3 * DAY,
            job: None,
        });
        self.record(i, None, "ordered local services", &[]);
    }
    pub(crate) fn accept_service(&mut self, i: Id) -> bool {
        let t = self.clock.now;
        let Some(s) = &mut self.services else {
            return false;
        };
        let p = &self.people[i];
        if i == 0
            || p.site != 0
            || p.destination.is_some()
            || p.health <= 0
            || p.hunger >= 100
            || p.fatigue >= 120
            || s.orders.iter().any(|o| o.job.is_some_and(|j| j.0 == i))
        {
            return false;
        }
        let Some(o) = s
            .orders
            .iter_mut()
            .find(|o| o.job.is_none() && o.buyer != i && o.expires > t)
        else {
            return false;
        };
        let wage = o.paid - o.paid * i64::from(s.policy.imports_percent) / 100;
        let minutes = wage as u64 * 60;
        let buyer = o.buyer;
        o.job = Some((
            i,
            t + minutes,
            Contract {
                debtor: Services,
                creditor: Resident(i),
                established: t,
                terms: Terms::Commission {
                    wage,
                    customer: buyer,
                },
            },
        ));
        self.schedule_task(i, TASK, minutes);
        self.record(i, Some(buyer), "accepted local commission", &[]);
        true
    }
    fn refund_service(&mut self, k: usize, expired: bool) {
        let s = self.services.as_mut().unwrap();
        let o = s.orders.remove(k).unwrap();
        if expired {
            s.expired += 1
        } else {
            s.cancelled += 1
        }
        self.ledger.cash(
            self.clock.now,
            ServiceRefund,
            Services,
            Resident(o.buyer),
            o.paid,
            &mut s.cash,
            &mut self.people[o.buyer].coins,
        );
        self.record(o.buyer, None, "refunded local commission", &[]);
    }
    pub(crate) fn cancel_services(&mut self, i: Id) {
        while let Some(k) = self.services.as_ref().and_then(|s| {
            s.orders
                .iter()
                .position(|o| o.buyer == i || o.job.is_some_and(|j| j.0 == i))
        }) {
            self.refund_service(k, false);
        }
    }
    pub(crate) fn service_tick(&mut self, i: Id) {
        let t = self.clock.now;
        let Some(s) = &self.services else { return };
        if s.orders.is_empty() {
            return;
        }
        // Expiry applies only to unclaimed offers. Acceptance fixes the terms.
        while let Some(k) = self
            .services
            .as_ref()
            .unwrap()
            .orders
            .iter()
            .position(|o| o.job.is_none() && o.expires <= t)
        {
            self.refund_service(k, true)
        }
        let s = self.services.as_mut().unwrap();
        let Some(k) = s
            .orders
            .iter()
            .position(|o| o.job.is_some_and(|j| j.0 == i))
        else {
            return;
        };
        let (_, end, contract) = s.orders[k].job.unwrap();
        let p = &mut self.people[i];
        if p.site != 0 || p.destination.is_some() || p.activity != TASK || t != end {
            self.refund_service(k, false);
            return;
        }
        let o = s.orders.remove(k).unwrap();
        let Terms::Commission { wage, .. } = contract.terms else {
            unreachable!()
        };
        let id = self.ledger.assess(contract, end);
        assert!(self.ledger.post(
            t,
            ServicePay,
            leg(Services, Resident(i), Coin, wage, &mut s.cash, &mut p.coins),
            None,
            Some(id)
        ));
        if o.paid > wage {
            assert!(self.ledger.post(
                t,
                ServiceImports,
                leg(
                    Services,
                    External,
                    Coin,
                    o.paid - wage,
                    &mut s.cash,
                    Outside
                ),
                None,
                None
            ));
        }
        self.contribute(i, wage);
        self.record(i, Some(o.buyer), "completed local commission", &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn market() -> World {
        let mut w = World::playable(53, 6);
        for i in [2, 3, 4] {
            w.place(i, 0);
            w.people[i].coins = 0;
            w.people[i].hunger = 0;
            w.people[i].fatigue = 0;
            w.clock.cancel(i);
        }
        w.people[2].coins = 100;
        w
    }
    // Zach wants local demand to pay for work. No opening subsidy, self-hiring,
    // double booking, early wages or second settlement after replay.
    #[test]
    fn only_completed_funded_work_pays_once() {
        let mut w = market();
        assert!(!w.accept_service(3));
        w.order_service(2);
        w.order_service(2);
        assert_eq!(w.services.as_ref().unwrap().balance(), 4);
        assert!(!w.accept_service(2));
        assert!(w.accept_service(3));
        assert!(!w.accept_service(4));
        assert_eq!(w.people[3].coins, 0);
        let mut replay: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for a in [&mut w, &mut replay] {
            a.clock.now = 180;
            a.service_tick(3);
            a.service_tick(3);
            assert_eq!((a.people[2].coins, a.people[3].coins), (96, 3));
            assert_eq!(a.services.as_ref().unwrap().balance(), 0);
            assert!(!a.accept_service(4));
            assert_eq!(a.ledger.recent().back().unwrap().reason, ServiceImports);
            assert_eq!(
                a.ledger
                    .recent()
                    .iter()
                    .find(|tx| tx.reason == ServicePay)
                    .unwrap()
                    .settlement
                    .unwrap()
                    .remaining,
                0
            );
        }
        assert_eq!(w.hash(), replay.hash());
    }
    // A customer may get their money back, never both the refund and paid work.
    #[test]
    fn unfilled_interrupted_and_fatal_orders_return_escrow() {
        for case in 0..4 {
            let mut w = market();
            w.order_service(2);
            if case == 0 {
                w.clock.now = 3 * DAY;
                assert!(!w.accept_service(3));
            } else {
                assert!(w.accept_service(3));
                match case {
                    1 => w.interrupt(3, 0),
                    2 => {
                        assert!(w.damage(None, 3, 1000));
                    }
                    _ => {
                        assert!(w.damage(None, 2, 1000));
                    }
                }
            }
            w.service_tick(3);
            assert_eq!(w.services.as_ref().unwrap().balance(), 0);
            assert_eq!(
                w.ledger
                    .recent()
                    .iter()
                    .filter(|tx| tx.reason == ServiceRefund)
                    .count(),
                1
            );
            assert!(!w.ledger.recent().iter().any(|tx| tx.reason == ServicePay));
        }
    }
    // Zach wants necessities and promises protected before proxy spending.
    // Earnings can prompt a purchase, but not with debt or the food reserve.
    #[test]
    fn private_budget_protects_food_debts_and_phases_out_categories() {
        let mut w = market();
        w.services.as_mut().unwrap().earn(2, 0, 30);
        w.clock.now = WEEK;
        w.people[2].coins = 14;
        w.order_service(2);
        assert_eq!(w.services.as_ref().unwrap().balance(), 0);
        w.people[2].coins = 16;
        let id = w.ledger.assess(
            Contract {
                debtor: Resident(2),
                creditor: Resident(3),
                established: 0,
                terms: Terms::Borrow { asset: Coin },
            },
            WEEK,
        );
        w.order_service(2);
        assert_eq!(w.services.as_ref().unwrap().balance(), 0);
        w.ledger.extinguish(id);
        w.people[2].hunger = 90;
        w.order_service(2);
        assert_eq!(w.services.as_ref().unwrap().balance(), 0);
        w.people[2].hunger = 0;
        w.order_service(2);
        assert_eq!(w.people[2].coins, 14);
        let mut policy = ServicePolicy::default();
        assert_eq!(policy.budget(100, 30, 1), 4);
        policy.abstract_categories[..3].fill(false);
        assert_eq!(policy.budget(100, 30, 1), 2);
        policy.abstract_categories.fill(false);
        assert_eq!(policy.budget(100, 30, 1), 0);
    }
    // A worker must read an offer locally. Remote availability cannot change a plan.
    #[test]
    fn funded_orders_are_private_until_a_market_visit() {
        let mut w = market();
        w.place(3, 1);
        w.order_service(2);
        assert!(!w.accept_service(3));
        w.place(3, 0);
        assert!(w.accept_service(3));
    }
}
