//! Legal title and settlement are authoritative. Residents only select
//! from opportunities posted at the market and their own financial state.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ownership {
    Communal,
    Private,
    Family,
    Concentrated,
    Mixed,
}
#[derive(Default, Clone, Copy, Serialize, Deserialize)]
pub struct Draws {
    pub paid: i64,
    pub reserve: i64,
    week: u64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct OwnershipBook {
    pub initial: Ownership,
    pub sponsor: bool,
    pub reserve_days: u8,
    pub distributions: i64,
    pub written_off: i64,
    pub successions: u64,
    pub investments: u64,
    pub funding_views: u64,
    pub affordable: u64,
    pub offers_seen: u64,
    next_funding: u64,
    family: Vec<i64>,
    cursor: Vec<usize>,
    pub(super) posted: Vec<Proposal>,
}
impl OwnershipBook {
    pub fn funds(&self) -> &[i64] {
        &self.family
    }
    pub(super) fn account(&mut self, h: Id) -> &mut i64 {
        &mut self.family[h]
    }
    pub(super) fn register(&mut self, t: u64) {
        self.investments += 1;
        self.next_funding = t + 30 * DAY;
        self.posted.clear();
    }
    pub(super) fn share(&mut self, w: &mut World) {
        for h in 0..self.family.len() {
            let n = self.family[h];
            if n == 0 {
                continue;
            }
            let members: Vec<_> = (1..w.people.len())
                .filter(|&j| w.member_home(j) == Some(h))
                .collect();
            assert!(!members.is_empty());
            let k = members.len();
            let extra = (n % k as i64) as usize;
            for j in 0..k {
                let i = members[(self.cursor[h] + j) % k];
                let amount = n / k as i64 + i64::from(j < extra);
                if amount > 0 {
                    w.ledger.cash(
                        w.clock.now,
                        Reason::FamilyShare,
                        Entity::FamilyCapital(h),
                        Resident(i),
                        amount,
                        &mut self.family[h],
                        &mut w.people[i].coins,
                    );
                    w.contribute(i, amount);
                }
            }
            self.cursor[h] = (self.cursor[h] + extra) % k;
        }
    }
    pub(super) fn wind_up(
        &mut self,
        w: &mut World,
        firm: Entity,
        f: &mut Company,
        minds: &mut [Mind],
    ) {
        f.settle_arrears(w, firm, minds);
        let debts: Vec<_> = w
            .ledger
            .outstanding()
            .filter(|d| d.source.debtor == firm)
            .copied()
            .collect();
        for d in debts {
            // A dissolved tenant has no future revenue or successor liability.
            // Record the loss even when the transaction tail is pruned.
            assert_eq!(f.cash, 0);
            self.written_off += d.remaining;
            w.ledger.extinguish(d.id);
            if let Resident(i) = d.source.creditor {
                w.record(
                    i,
                    None,
                    &format!("business closed owing {} coins", d.remaining),
                    &[],
                );
            }
        }
    }
}
impl Company {
    pub(super) fn settle_arrears(&mut self, w: &mut World, firm: Entity, minds: &mut [Mind]) {
        let claims: Vec<_> = w
            .ledger
            .outstanding()
            .filter(|d| {
                d.source.debtor == firm
                    && d.overdue(w.clock.now)
                    && matches!(d.source.terms, Agreement::Work { .. })
            })
            .map(|d| d.id)
            .collect();
        for id in claims {
            self.pay_wage(w, firm, id, minds);
        }
    }
    pub(super) fn distribute(
        &mut self,
        w: &mut World,
        firm: Entity,
        o: &mut OwnershipBook,
        tr: Terms,
        q: Quote,
    ) {
        if o.reserve_days == 0 {
            return;
        }
        let week = w.clock.now / (7 * DAY);
        let d = self.distributions.get_or_insert_with(Draws::default);
        if week <= d.week {
            return;
        }
        d.week = week;
        // Reserve for a full production week at quoted input prices, including
        // overhead, leases and wages. Neither investment nor forecast sales earn a draw.
        d.reserve = i64::from(o.reserve_days)
            * (tr.overhead + self.rent + tr.capacity as i64 * tr.runs * (tr.wage + q.input));
        let owed: i64 = w
            .ledger
            .outstanding()
            .filter(|c| c.source.debtor == firm)
            .map(|c| c.remaining)
            .sum();
        let amount = (self.total.profit() - d.paid - self.today.wages - owed)
            .min(self.cash - d.reserve - owed);
        if amount <= 0 {
            return;
        }
        let (recipient, account) =
            owner_account(self.owner, Some(o), &mut w.people, &mut w.treasury);
        w.ledger.cash(
            w.clock.now,
            Reason::Distribution,
            firm,
            recipient,
            amount,
            &mut self.cash,
            account,
        );
        if let Resident(i) = recipient {
            w.contribute(i, amount);
        }
        d.paid += amount;
        o.distributions += amount;
    }
}
impl World {
    pub(crate) fn initialize_ownership(&mut self, initial: Ownership, sponsor: bool) {
        let mut town = self.town.take().unwrap();
        let first = town.properties[0].company.as_ref().unwrap().manager;
        for (j, p) in town.properties.iter_mut().enumerate() {
            let f = p.company.as_mut().unwrap();
            f.owner = match initial {
                Ownership::Communal => Owner::Village,
                Ownership::Private => Owner::Individual(f.manager),
                Ownership::Concentrated => Owner::Individual(first),
                Ownership::Mixed if j == 0 => Owner::Village,
                Ownership::Mixed => Owner::Individual(f.manager),
                Ownership::Family => {
                    let h = self.people[f.manager].home;
                    Owner::Family(
                        (1..self.people.len())
                            .find(|&i| self.member_home(i) == Some(h))
                            .unwrap(),
                    )
                }
            };
        }
        town.ownership = Some(OwnershipBook {
            initial,
            sponsor,
            reserve_days: 7,
            distributions: 0,
            written_off: 0,
            successions: 0,
            funding_views: 0,
            offers_seen: 0,
            affordable: 0,
            investments: 0,
            next_funding: 0,
            family: vec![0; self.places.len()],
            cursor: vec![0; self.places.len()],
            posted: vec![],
        });
        self.town = Some(town);
    }
    fn valid_title(&self, to: Owner) -> bool {
        match to {
            Owner::Village => true,
            Owner::Individual(i) => self.people.get(i).is_some_and(|p| p.health > 0),
            Owner::Family(i) => self.member_home(i).is_some(),
        }
    }
    /// Separate deeds. A stale tenant generation cannot convey a replacement.
    pub fn convey(&mut self, site: Id, tenant: Option<u64>, from: Owner, to: Owner) -> bool {
        if !self.valid_title(to) || !self.valid_title(from) || from == to {
            return false;
        }
        let Some(t) = self.town.as_mut().filter(|t| t.ownership.is_some()) else {
            return false;
        };
        let Some(p) = t.properties.iter_mut().find(|p| p.site == site) else {
            return false;
        };
        let title = if let Some(g) = tenant {
            if p.generation != g {
                return false;
            }
            let Some(f) = p.company.as_mut() else {
                return false;
            };
            &mut f.owner
        } else {
            &mut p.owner
        };
        if *title != from {
            return false;
        }
        *title = to;
        true
    }
    pub(crate) fn succeed_owner(&mut self, v: Id, dead: bool) {
        if !self.town.as_ref().is_some_and(|t| t.ownership.is_some()) {
            return;
        }
        let h = self.people[v].home;
        let relative = (1..self.people.len()).find(|&i| self.member_home(i) == Some(h));
        let heir = if dead { self.successor(v) } else { Some(v) };
        if dead {
            self.ledger.inherit_wages(v, heir);
            if heir.is_none() {
                let amount = self.people[v].coins;
                self.ledger.cash(
                    self.clock.now,
                    Reason::Inheritance,
                    Resident(v),
                    Village,
                    amount,
                    &mut self.people[v].coins,
                    &mut self.treasury,
                );
            }
        }
        let t = self.town.as_mut().unwrap();
        let o = t.ownership.as_mut().unwrap();
        for p in &mut t.properties {
            for title in
                std::iter::once(&mut p.owner).chain(p.company.as_mut().map(|f| &mut f.owner))
            {
                *title = match *title {
                    Owner::Individual(i) if i == v && dead => {
                        heir.map_or(Owner::Village, Owner::Individual)
                    }
                    Owner::Family(i) if i == v => relative.map_or_else(
                        || heir.map_or(Owner::Village, Owner::Individual),
                        Owner::Family,
                    ),
                    _ => continue,
                };
                o.successions += 1;
            }
        }
    }
}
impl Town {
    // The village publishes a bounded investment offer, not its cash balance.
    // Match a missing trade on village land. Recheck resources at signing.
    pub(super) fn publish_funding(&mut self, w: &World) {
        let Some(o) = &mut self.ownership else { return };
        o.posted.clear();
        if !o.sponsor || w.clock.now < o.next_funding {
            return;
        }
        o.posted.extend(self.listings.iter().copied().filter(|p| {
            p.daily > 0
                && p.daily * 7 > p.cost
                && p.capital + p.cost <= w.treasury / 10
                && self
                    .properties
                    .iter()
                    .any(|x| x.site == p.site && x.owner == Owner::Village)
                && !self
                    .properties
                    .iter()
                    .any(|x| x.company.as_ref().is_some_and(|f| f.kind == p.kind))
        }));
    }
    pub(super) fn public_offer(&self, w: &World, i: Id) -> Option<Proposal> {
        let o = self.ownership.as_ref()?;
        let p = &w.people[i];
        if i == 0
            || p.site != 0
            || p.destination.is_some()
            || p.health <= 0
            || p.hunger >= 100
            || p.fatigue >= 120
            || self.minds[i].contract.is_some()
        {
            return None;
        }
        o.posted
            .iter()
            .filter(|x| self.listings.contains(x))
            .max_by_key(|x| x.daily * 7 - x.cost)
            .copied()
    }
    pub(super) fn can_sponsor(&self, w: &World, i: Id, x: Proposal) -> bool {
        self.public_offer(w, i) == Some(x)
            && x.capital + x.cost <= w.treasury / 10
            && self
                .properties
                .iter()
                .any(|p| p.site == x.site && p.owner == Owner::Village)
            && !self.properties.iter().any(|p| {
                p.company
                    .as_ref()
                    .is_some_and(|f| f.kind == x.kind || f.manager == i)
            })
    }
}
