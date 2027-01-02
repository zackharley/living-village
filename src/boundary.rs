//! Offline trade experiments. Limits roll over lazily at the next offer.
use super::*;
use economy::{
    Asset::{Coin, Good},
    Entity, Reason,
    Store::Outside,
    leg,
};

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Offer {
    pub units: Option<u32>,
    pub price: u32,
    pub period: u64,
    pub start: u64,
    pub stop: Option<u64>,
    #[serde(default)]
    window: u64,
    #[serde(default)]
    filled: u64,
}
impl Offer {
    pub fn new(units: Option<u32>, price: u32, period: u64, start: u64, stop: Option<u64>) -> Self {
        Self {
            units,
            price,
            period,
            start,
            stop,
            window: 0,
            filled: 0,
        }
    }
    pub(crate) fn accept(&mut self, t: u64, n: i64) -> i64 {
        if t < self.start || self.stop.is_some_and(|end| t >= end) || n <= 0 {
            return 0;
        }
        let window = (t - self.start).checked_div(self.period).unwrap_or(0);
        if window != self.window {
            self.window = window;
            self.filled = 0;
        }
        let count = self.units.map_or(n, |limit| {
            n.min(u64::from(limit).saturating_sub(self.filled) as i64)
        });
        self.filled += count as u64;
        count
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Boundary {
    pub buyers: [Option<Offer>; 12],
    pub suppliers: [Option<Offer>; 12],
    pub exports: [i64; 12],
    pub imports: [i64; 12],
    pub receipts: [i64; 12],
    pub costs: [i64; 12],
    pub rejected: [i64; 12],
    pub meals: i64,
    pub tools_used: i64,
    pub withdrawn: [i64; 12],
    pub ingredients: [i64; 12],
}
impl Boundary {
    pub(crate) fn sell(&mut self, g: usize, t: u64, requested: i64) -> (i64, i64) {
        let (n, price) = self.buyers[g].as_mut().map_or((requested, 1), |o| {
            (o.accept(t, requested), i64::from(o.price))
        });
        let paid = n * price;
        self.exports[g] += n;
        self.receipts[g] += paid;
        self.rejected[g] += requested - n;
        (n, paid)
    }
}
impl World {
    pub(crate) fn export(
        &mut self,
        firm: Entity,
        g: usize,
        requested: i64,
        till: &mut i64,
    ) -> (i64, i64) {
        let b = self.boundary.as_mut().unwrap();
        let mut offer = b.buyers[g];
        let (n, price) = offer.as_mut().map_or((requested, 1), |o| {
            (o.accept(self.clock.now, requested), i64::from(o.price))
        });
        let paid = n * price;
        if n > 0
            && !self.ledger.post(
                self.clock.now,
                Reason::Export,
                leg(
                    firm,
                    Entity::External,
                    Good(g),
                    n,
                    &mut self.stock[g],
                    Outside,
                ),
                (paid > 0).then(|| leg(Entity::External, firm, Coin, paid, Outside, till)),
                None,
            )
        {
            return (0, 0);
        }
        b.buyers[g] = offer;
        b.exports[g] += n;
        b.receipts[g] += paid;
        b.rejected[g] += requested - n;
        self.export_income += paid;
        (n, paid)
    }
    /// Import only against an explicit order. Never spend a resident's purse.
    pub fn restock(&mut self, g: usize, target: u32) -> i64 {
        let Some(b) = self.boundary.as_mut() else {
            return 0;
        };
        let Some(Some(o)) = b.suppliers.get_mut(g) else {
            return 0;
        };
        let price = i64::from(o.price);
        let room = i64::from(target).min(self.people.len() as i64 * 10) - self.stock[g];
        let mut quote = *o;
        let n = quote.accept(
            self.clock.now,
            room.min(self.treasury.checked_div(price).unwrap_or(room)),
        );
        let cost = n * price;
        if n == 0
            || !self.ledger.post(
                self.clock.now,
                Reason::Import,
                leg(
                    Entity::External,
                    Entity::Village,
                    Good(g),
                    n,
                    Outside,
                    &mut self.stock[g],
                ),
                (cost > 0).then(|| {
                    leg(
                        Entity::Village,
                        Entity::External,
                        Coin,
                        cost,
                        &mut self.treasury,
                        Outside,
                    )
                }),
                None,
            )
        {
            return 0;
        }
        *o = quote;
        b.imports[g] += n;
        b.costs[g] += cost;
        n
    }
}

impl World {
    pub fn accounts(&self) -> (i64, [i64; 12]) {
        let mut goods = self.stock;
        let mut cash = self.treasury
            + self.bakery().map_or(0, |b| b.till)
            + self.enterprise(1).map_or(0, |b| b.till)
            + self
                .living_book()
                .map_or(0, |b| b.diaries.iter().map(|d| d.due).sum());
        for p in &self.people {
            cash += p.coins;
            for (n, count) in goods.iter_mut().zip(p.inventory) {
                *n += i64::from(count);
            }
        }
        goods[9] += self
            .planning
            .plans
            .values()
            .map(|p| i64::from(p.kits))
            .sum::<i64>();
        if let Some(s) = &self.society {
            cash += s.fund;
            goods[0] += i64::from(s.reserve)
                + s.pantries.iter().map(|n| i64::from(*n)).sum::<i64>()
                + s.provisions.iter().filter(|&&p| p).count() as i64;
            goods[4] += s.flour_waiting;
            goods[7] += s.wood_waiting;
        }
        if let Some(a) = &self.town {
            cash += a.balances(&mut goods)
        }
        cash += self
            .finances
            .as_ref()
            .map_or(0, |f| f.balances().iter().sum::<i64>());
        cash += self.services.as_ref().map_or(0, |s| s.balance());
        (cash, goods)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quota_survives_reload_and_refreshes_once() {
        let mut w = World::new(7, 50);
        w.stock[7] = 0;
        let mut b = Boundary::default();
        b.suppliers[7] = Some(Offer::new(Some(3), 2, 60, 1, Some(121)));
        w.boundary = Some(Box::new(b));
        assert_eq!(w.restock(7, 10), 0);
        w.clock.now = 1;
        w.treasury = 5;
        assert_eq!(w.restock(7, 10), 2);
        assert_eq!(w.treasury, 1);
        w.treasury = 30;
        let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for v in [&mut w, &mut copy] {
            assert_eq!(v.restock(7, 10), 1);
            assert_eq!(v.restock(7, 10), 0);
            v.clock.now = 61;
            assert_eq!(v.restock(7, 10), 3);
            v.clock.now = 121;
            assert_eq!(v.restock(7, 10), 0);
            assert_eq!(v.treasury, 22);
        }
        assert!(serde_json::to_vec(&w).unwrap() == serde_json::to_vec(&copy).unwrap());
    }
    #[test]
    fn competing_claims_share_one_allowance() {
        let mut b = Boundary::default();
        b.buyers[1] = Some(Offer::new(Some(3), 4, 0, 0, None));
        assert_eq!(b.sell(1, 4, 2), (2, 8));
        assert_eq!(b.sell(1, 4, 2), (1, 4));
        assert_eq!(b.sell(1, DAY, 2), (0, 0));
        assert_eq!(b.rejected[1], 3);
        assert_eq!(b.sell(0, 4, 14), (14, 14));
    }
    #[test]
    fn rejected_goods_and_no_payment() {
        let mut w = World::new(7, 50);
        let mut b = Boundary::default();
        b.buyers[1] = Some(Offer::new(Some(0), 1, 0, 0, None));
        w.boundary = Some(Box::new(b));
        w.place(1, 1);
        w.stock[1] = 500;
        let before = w.accounts();
        assert!(w.work(1));
        assert_eq!(w.stock[1], 502);
        assert_eq!(w.accounts().0, before.0);
    }
}
