//! Settlement only. Domain transitions check authority, location and eligibility.
//! Endpoints borrow the actual stores, so no second copy of balances can drift.
use super::{GOODS, Id, Person};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Entity {
    Resident(Id),
    Household(Id), // existing pantry, indexed by home
    FamilyCapital(Id),
    Business { site: Id, generation: u64 },
    Village,
    Relief,
    Services,
    External,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Asset {
    Coin,
    Good(Id),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reason {
    Purchase,
    ServiceOrder,
    ServiceRefund,
    ServicePay,
    ServiceImports,
    Inputs,
    Import,
    Export,
    Overhead,
    Capital,
    Distribution,
    FamilyShare,
    PublicInvestment,
    Conversion,
    Closure,
    Payroll,
    Rent,
    Casual,
    Dues,
    Gift,
    Theft,
    Inheritance,
    FamilyHelp,
    Pantry,
    Contribution,
    FoodDraw,
    Dissolution,
    Restitution,
    Loan,
    Repayment,
    Relief,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transfer {
    pub from: Entity,
    pub to: Entity,
    pub asset: Asset,
    pub amount: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contract<T> {
    pub debtor: Entity,
    pub creditor: Entity,
    pub established: u64,
    pub terms: T,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Terms {
    Work { wage: i64 },
    Commission { wage: i64, customer: Id },
    Lease { daily: i64 },
    Borrow { asset: Asset },
}
impl Contract<Terms> {
    fn assessment(self) -> (Asset, i64, Reason) {
        match self.terms {
            Terms::Work { wage } => (Asset::Coin, wage, Reason::Payroll),
            Terms::Commission { wage, .. } => (Asset::Coin, wage, Reason::ServicePay),
            Terms::Lease { daily } => (Asset::Coin, daily, Reason::Rent),
            Terms::Borrow { asset } => (asset, 1, Reason::Repayment),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Obligation {
    pub id: u64,
    pub source: Contract<Terms>,
    pub due: u64,
    pub original: i64,
    pub remaining: i64,
}
impl Obligation {
    pub fn overdue(&self, now: u64) -> bool {
        self.remaining > 0 && now >= self.due
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transaction {
    pub id: u64,
    pub minute: u64,
    pub reason: Reason,
    pub first: Transfer,
    pub second: Option<Transfer>,
    /// Snapshot after payment. Closing a claim does not erase its provenance.
    pub settlement: Option<Obligation>,
}

pub(crate) enum Store<'a> {
    Signed(&'a mut i64),
    Pack(&'a mut u32),
    Outside,
}
impl<'a> From<&'a mut i64> for Store<'a> {
    fn from(v: &'a mut i64) -> Self {
        Self::Signed(v)
    }
}
impl<'a> From<&'a mut u32> for Store<'a> {
    fn from(v: &'a mut u32) -> Self {
        Self::Pack(v)
    }
}
impl Store<'_> {
    fn can(&self, e: Entity, n: i64) -> bool {
        match self {
            Self::Outside => e == Entity::External,
            Self::Signed(v) => e != Entity::External && v.checked_add(n).is_some_and(|x| x >= 0),
            Self::Pack(v) => {
                e != Entity::External
                    && i64::from(**v)
                        .checked_add(n)
                        .is_some_and(|x| u32::try_from(x).is_ok())
            }
        }
    }
    fn change(&mut self, n: i64) {
        match self {
            Self::Signed(v) => **v += n,
            Self::Pack(v) => **v = (i64::from(**v) + n) as u32,
            Self::Outside => {}
        }
    }
}
pub(crate) struct Leg<'a>(Transfer, Store<'a>, Store<'a>);
pub(crate) fn leg<'a>(
    from: Entity,
    to: Entity,
    asset: Asset,
    amount: i64,
    src: impl Into<Store<'a>>,
    dst: impl Into<Store<'a>>,
) -> Leg<'a> {
    Leg(
        Transfer {
            from,
            to,
            asset,
            amount,
        },
        src.into(),
        dst.into(),
    )
}
impl Leg<'_> {
    fn valid(&self) -> bool {
        let t = self.0;
        t.amount > 0
            && t.from != t.to
            && !matches!(t.asset,Asset::Good(g) if g>=GOODS.len())
            && self.1.can(t.from, -t.amount)
            && self.2.can(t.to, t.amount)
    }
    fn apply(mut self) -> Transfer {
        self.1.change(-self.0.amount);
        self.2.change(self.0.amount);
        self.0
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Ledger {
    active: bool,
    sequence: u64,
    issued: u64,
    open: BTreeMap<u64, Obligation>,
    recent: VecDeque<Transaction>,
}
impl Ledger {
    pub(crate) fn enable(&mut self) {
        self.active = true;
    }
    pub fn inactive(&self) -> bool {
        !self.active
    }
    pub fn recent(&self) -> &VecDeque<Transaction> {
        &self.recent
    }
    pub fn sequence(&self) -> u64 {
        self.sequence
    }
    pub fn omitted(&self) -> u64 {
        self.sequence - self.recent.len() as u64
    }
    pub fn claim(&self, id: u64) -> Option<Obligation> {
        self.open.get(&id).copied()
    }
    pub fn outstanding(&self) -> impl Iterator<Item = &Obligation> {
        self.open.values()
    }
    // Estate transition preserves an inherited receivable. A debt to
    // oneself is extinguished, as is the deceased borrower's promise.
    pub(crate) fn inherit(&mut self, id: u64, heir: Id) -> bool {
        let Some(d) = self.open.get_mut(&id) else {
            return false;
        };
        if d.source.debtor == Entity::Resident(heir) {
            self.open.remove(&id);
            return false;
        }
        d.source.creditor = Entity::Resident(heir);
        true
    }
    pub(crate) fn inherit_wages(&mut self, v: Id, heir: Option<Id>) {
        for d in self.open.values_mut() {
            if d.source.creditor == Entity::Resident(v)
                && matches!(d.source.terms, Terms::Work { .. })
            {
                d.source.creditor = heir.map_or(Entity::Village, Entity::Resident);
            }
        }
    }
    pub(crate) fn extinguish(&mut self, id: u64) {
        self.open.remove(&id);
    }
    pub(crate) fn assess(&mut self, source: Contract<Terms>, due: u64) -> u64 {
        let (_, amount, _) = source.assessment();
        assert!(amount > 0 && source.debtor != source.creditor && due >= source.established);
        self.issued += 1;
        let id = self.issued;
        self.open.insert(
            id,
            Obligation {
                id,
                source,
                due,
                original: amount,
                remaining: amount,
            },
        );
        id
    }
    // Zach's decision: a spot trade needs no persistent agreement. Validate
    // every leg before changing any store, claim or history.
    pub(crate) fn post(
        &mut self,
        minute: u64,
        reason: Reason,
        first: Leg<'_>,
        second: Option<Leg<'_>>,
        claim: Option<u64>,
    ) -> bool {
        if !first.valid() || second.as_ref().is_some_and(|l| !l.valid()) {
            return false;
        }
        let settlement = if let Some(id) = claim {
            let Some(mut due) = self.open.get(&id).copied() else {
                return false;
            };
            let t = first.0;
            let (asset, _, purpose) = due.source.assessment();
            if second.is_some()
                || t.from != due.source.debtor
                || t.to != due.source.creditor
                || asset != t.asset
                || reason != purpose
                || t.amount > due.remaining
                || minute < due.source.established
            {
                return false;
            }
            due.remaining -= t.amount;
            if due.remaining == 0 {
                self.open.remove(&id);
            } else {
                self.open.insert(id, due);
            }
            Some(due)
        } else {
            None
        };
        let first = first.apply();
        let second = second.map(Leg::apply);
        if self.active {
            self.sequence += 1;
            if self.recent.len() == 64 {
                self.recent.pop_front();
            }
            self.recent.push_back(Transaction {
                id: self.sequence,
                minute,
                reason,
                first,
                second,
                settlement,
            });
        }
        true
    }
    pub(crate) fn cash(
        &mut self,
        t: u64,
        reason: Reason,
        from: Entity,
        to: Entity,
        n: i64,
        a: &mut i64,
        b: &mut i64,
    ) {
        if n != 0 {
            assert!(self.post(t, reason, leg(from, to, Asset::Coin, n, a, b), None, None));
        }
    }
    pub(crate) fn between(
        &mut self,
        t: u64,
        reason: Reason,
        people: &mut [Person],
        from: Id,
        to: Id,
        asset: Asset,
        n: i64,
        claim: Option<u64>,
    ) -> bool {
        if from == to || from >= people.len() || to >= people.len() {
            return false;
        }
        let (low, high) = people.split_at_mut(from.max(to));
        let (a, b) = if from < to {
            (&mut low[from], &mut high[0])
        } else {
            (&mut high[0], &mut low[to])
        };
        let (x, y) = (Entity::Resident(from), Entity::Resident(to));
        let movement = match asset {
            Asset::Coin => leg(x, y, asset, n, &mut a.coins, &mut b.coins),
            Asset::Good(g) if g < GOODS.len() => {
                leg(x, y, asset, n, &mut a.inventory[g], &mut b.inventory[g])
            }
            _ => return false,
        };
        self.post(t, reason, movement, None, claim)
    }
}

#[cfg(test)]
mod tests {
    use super::Asset::*;
    use super::Entity::*;
    use super::*;
    use crate::{DAY, World};

    // Zach's rule: walk-up sales are standalone. No contract is manufactured
    // and a full pack must not cost a penny or advance seller rotation.
    #[test]
    fn spot_trade_commits_both_legs_or_neither() {
        let mut w = World::playable(53, 6);
        w.advance(600);
        w.place(0, 0);
        w.people[0].coins = 5;
        w.people[0].inventory[0] = u32::MAX;
        let before = w.hash();
        assert!(!w.buy(0, 0));
        assert_eq!(before, w.hash());
        w.people[0].inventory[0] = 0;
        let issued = w.ledger.issued;
        let balances = w.accounts();
        assert!(w.buy(0, 0));
        assert_eq!(w.accounts(), balances);
        assert_eq!(issued, w.ledger.issued);
        let t = w.ledger.recent().back().unwrap();
        assert_eq!(t.reason, Reason::Purchase);
        assert!(t.settlement.is_none());
        let delivery = t.second.unwrap();
        assert_eq!(
            (delivery.from, delivery.to, delivery.asset),
            (t.first.to, Resident(0), Good(0))
        );
        assert_eq!(w.people[0].inventory[0], 1);
    }

    // Partial payments reduce the original promise. A wrong creditor, a
    // duplicate, or an overpayment must not change any balance or claim.
    #[test]
    fn debt_outlives_receipts_and_settles_once() {
        let mut book = Ledger::default();
        book.enable();
        let contract = Contract {
            debtor: Business {
                site: 1,
                generation: 2,
            },
            creditor: Resident(2),
            established: 1,
            terms: Terms::Work { wage: 10 },
        };
        let id = book.assess(contract, 2);
        let (mut cash, mut purse) = (16i64, 0i64);
        let mut pay = |book: &mut Ledger, who, n| {
            book.post(
                3,
                Reason::Payroll,
                leg(contract.debtor, who, Coin, n, &mut cash, &mut purse),
                None,
                Some(id),
            )
        };
        assert!(!pay(&mut book, Resident(3), 6));
        assert!(pay(&mut book, Resident(2), 6));
        assert!(!pay(&mut book, Resident(2), 5));
        let mut till = 100i64;
        let mut wallet = 0i64;
        for _ in 0..70 {
            book.cash(
                3,
                Reason::Casual,
                Village,
                Resident(1),
                1,
                &mut till,
                &mut wallet,
            );
        }
        let mut restored: Ledger =
            serde_json::from_slice(&serde_json::to_vec(&book).unwrap()).unwrap();
        assert_eq!(restored.omitted(), 7);
        let due = restored.claim(id).unwrap();
        assert!(due.overdue(DAY));
        assert_eq!((due.original, due.remaining), (10, 4));
        assert!(pay(&mut restored, Resident(2), 4));
        assert!(!pay(&mut restored, Resident(2), 1));
        assert!(restored.claim(id).is_none());
        assert_eq!((cash, purse), (6, 10));
    }

    #[test]
    fn failed_exchange_keeps_both_balances_and_history() {
        let mut book = Ledger::default();
        book.enable();
        let (mut a, mut b, mut stock, mut bag) = (5i64, 1i64, 0i64, 0u32);
        assert!(!book.post(
            0,
            Reason::Purchase,
            leg(Resident(2), Village, Coin, 3, &mut a, &mut b),
            Some(leg(Village, Resident(2), Good(0), 1, &mut stock, &mut bag)),
            None
        ));
        assert_eq!((a, b, stock, bag), (5, 1, 0, 0));
        assert!(book.recent().is_empty());
    }
}
