//! Optional M105 settlement. Properties persist across tenant changes.
use super::*;
use economy::{
    Asset::{Coin, Good},
    Contract,
    Entity::{self, Business, External, Resident, Village},
    Reason,
    Store::Outside,
    Terms as Agreement, leg,
};
use std::collections::{BTreeMap, VecDeque};
pub mod mind;
mod ownership;
use mind::*;
use mind::{Plan, Source, Terms};
pub use ownership::*;
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub positions: usize,
    pub storage: i64,
    pub overhead: i64,
    pub factor: i64,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Trade {
    pub name: String,
    pub visual: String,
    pub minimum: usize,
    pub product: String,
    pub inputs: BTreeMap<String, i64>,
    pub yield_units: i64,
    pub minutes: u64,
    pub open: u64,
    pub close: u64,
    pub wage: i64,
    pub overhead_percent: i64,
    pub conversion: i64,
    pub days: u64,
    pub export: bool,
}
fn good(s: &str) -> usize {
    GOODS.iter().position(|x| *x == s).unwrap()
}
impl Trade {
    fn terms(&self, size: &Size) -> Terms {
        Terms {
            capacity: size.positions,
            wage: self.wage,
            units: self.yield_units,
            runs: ((self.close - self.open) * 60 / self.minutes) as i64,
            overhead: (size.overhead * self.overhead_percent + 99) / 100,
        }
    }
    fn valid(&self) -> bool {
        self.open < self.close
            && self.close <= 24
            && self.minutes > 0
            && self.minutes <= (self.close - self.open) * 60
            && self.yield_units > 0
            && (1..=10000).contains(&self.wage)
            && (0..=1000000).contains(&self.conversion)
            && (1..=3650).contains(&self.days)
            && (0..=10000).contains(&self.overhead_percent)
            && GOODS.contains(&self.product.as_str())
            && self
                .inputs
                .iter()
                .all(|(s, n)| (1..=1000000).contains(n) && GOODS.contains(&s.as_str()))
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    // Only archived experiments predate explicit sourcing.
    #[serde(default)]
    imports: Option<BTreeMap<String, u32>>,
    pub openings: Vec<(usize, Id, usize)>,
    pub sizes: Vec<Size>,
    pub businesses: Vec<Trade>,
}
impl Catalog {
    pub fn parse(s: &str) -> Option<Self> {
        let c = Self::parse_research(s)?;
        let imports = c.imports.as_ref()?;
        if imports
            .iter()
            .any(|(g, price)| !GOODS.contains(&g.as_str()) || *price == 0)
        {
            return None;
        }
        // Resolve from imports and primary producers. A closed dependency
        // cycle cannot bootstrap itself from the village's starting stock.
        let mut known: std::collections::BTreeSet<_> = imports.keys().collect();
        loop {
            let before = known.len();
            for b in &c.businesses {
                if b.name.trim().is_empty() || b.visual.trim().is_empty() {
                    return None;
                }
                if b.inputs.keys().all(|g| known.contains(g)) {
                    known.insert(&b.product);
                }
            }
            if known.len() == before {
                break;
            }
        }
        if !known.iter().any(|g| g.as_str() == "bread")
            || c.businesses
                .iter()
                .any(|b| !b.inputs.keys().all(|g| known.contains(g)))
        {
            return None;
        }
        Some(c)
    }
    fn parse_research(s: &str) -> Option<Self> {
        let c: Self = serde_json::from_str(s).ok()?;
        let mut sites = std::collections::BTreeSet::new();
        (c.sizes.len() == 3
            && !c.openings.is_empty()
            && c.openings.iter().all(|&(k, site, size)| {
                site > 0
                    && site < 15
                    && sites.insert(site)
                    && size < 3
                    && c.businesses.get(k).is_some_and(|b| b.minimum <= size)
            })
            && c.sizes.iter().all(|s| {
                (1..=1000).contains(&s.positions)
                    && (1..=1_000_000).contains(&s.storage)
                    && (0..=10000).contains(&s.overhead)
                    && (1..=100).contains(&s.factor)
            })
            && c.businesses
                .iter()
                .all(|b| b.valid() && b.minimum < 3 && b.yield_units <= c.sizes[b.minimum].storage))
        .then_some(c)
    }
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Account {
    pub sales: i64,
    pub purchases: i64,
    pub materials: i64,
    pub wages: i64,
    pub overhead: i64,
    pub rent: i64,
    pub sold: i64,
    pub made: i64,
    pub shifts: i64,
}
impl Account {
    pub fn profit(&self) -> i64 {
        self.sales - self.materials - self.wages - self.overhead - self.rent
    }
    pub fn flow(&self) -> i64 {
        self.profit() + self.materials - self.purchases
    }
    fn add(&mut self, a: Self) {
        self.sales += a.sales;
        self.purchases += a.purchases;
        self.materials += a.materials;
        self.wages += a.wages;
        self.overhead += a.overhead;
        self.rent += a.rent;
        self.sold += a.sold;
        self.made += a.made;
        self.shifts += a.shifts;
    }
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
struct Lot {
    count: i64,
    value: i64,
}
impl Lot {
    fn take(&mut self, n: i64) -> i64 {
        assert!(n > 0 && n <= self.count);
        let cost = self.value * n / self.count;
        self.count -= n;
        self.value -= cost;
        cost
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Company {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distributions: Option<Draws>,
    pub kind: usize,
    pub manager: Id,
    pub owner: Owner,
    pub cash: i64,
    pub opening: i64,
    pub rent: i64,
    pub staff: Vec<Id>,
    pub positions: usize,
    pub target: i64,
    pub left: i64,
    pub today: Account,
    pub total: Account,
    pub history: VecDeque<Account>,
    pub dropped: u64,
    pub ready: u64,
    pub idle: u64,
    pub offered: i64,
    pub margin: i64,
    lots: [Lot; 12],
    book: Option<Records>,
    jobs: BTreeMap<Id, (u64, Contract<Agreement>)>,
    // Learner -> (teacher, end of the teacher's paid ticket, completed).
    #[serde(default)]
    lessons: BTreeMap<Id, (Id, u64, bool)>,
    pub attendance: Vec<Id>,
    pub max_attendance: usize,
}
impl Company {
    fn pay_wage(&mut self, w: &mut World, firm: Entity, id: u64, minds: &mut [Mind]) -> i64 {
        let Some(due) = w.ledger.claim(id) else {
            return 0;
        };
        if due.source.creditor == Village
            && due.source.debtor == firm
            && matches!(due.source.terms, Agreement::Work { .. })
        {
            let n = self.cash.min(due.remaining);
            if n > 0
                && w.ledger.post(
                    w.clock.now,
                    Reason::Payroll,
                    leg(firm, Village, Coin, n, &mut self.cash, &mut w.treasury),
                    None,
                    Some(id),
                )
            {
                self.today.wages += n;
                return n;
            }
            return 0;
        }
        let Resident(i) = due.source.creditor else {
            return 0;
        };
        let n = self.cash.min(due.remaining);
        if due.source.debtor != firm
            || !matches!(due.source.terms, Agreement::Work { .. })
            || n <= 0
            || w.people[i].health <= 0
        {
            return 0;
        }
        if !w.ledger.post(
            w.clock.now,
            Reason::Payroll,
            leg(
                firm,
                Resident(i),
                Coin,
                n,
                &mut self.cash,
                &mut w.people[i].coins,
            ),
            None,
            Some(id),
        ) {
            return 0;
        }
        w.contribute(i, n);
        self.today.wages += n;
        minds[i].wages += n;
        n
    }

    fn new(kind: usize, owner: Owner, manager: Id, cash: i64, rent: i64, ready: u64) -> Self {
        Self {
            distributions: None,
            kind,
            owner,
            manager,
            cash,
            opening: cash,
            rent,
            staff: vec![],
            positions: 0,
            target: 0,
            left: 0,
            today: Account::default(),
            total: Account::default(),
            history: VecDeque::new(),
            dropped: 0,
            ready,
            idle: 0,
            offered: 0,
            margin: 0,
            lots: [Lot::default(); 12],
            book: None,
            jobs: BTreeMap::new(),
            lessons: BTreeMap::new(),
            attendance: vec![],
            max_attendance: 0,
        }
    }
    pub fn inventory_cost(&self) -> i64 {
        self.lots.iter().map(|l| l.value).sum()
    }
    /// Completed accounting days only. Current work is available in today.
    pub fn statement(&self, days: usize) -> Account {
        let mut a = Account::default();
        for d in self.history.iter().rev().take(days) {
            a.add(*d)
        }
        a
    }
    pub fn records(&self, actor: Id) -> Option<Records> {
        if actor == self.manager
            || matches!(self.owner,Owner::Family(i)|Owner::Individual(i) if i==actor)
        {
            self.book
        } else {
            None
        }
    }
    pub fn destroy_records(&mut self, actor: Id) -> bool {
        if self.records(actor).is_none() {
            return false;
        }
        self.book = None;
        true
    }
    fn inspect(&mut self, t: u64) {
        self.book = Some(Records {
            at: t,
            cash: self.cash,
            materials: self.lots.map(|l| l.count),
            sold: self.history.back().map_or(0, |a| a.sold),
            unsold: self.offered,
            profit: self.statement(7).profit(),
        });
    }
    fn close_day(&mut self) {
        self.total.add(self.today);
        self.history.push_back(std::mem::take(&mut self.today));
        if self.history.len() > 30 {
            self.history.pop_front();
            self.dropped += 1;
        }
        self.attendance.clear();
    }
    fn check(&self, size: &Size) {
        let mut a = self.total;
        a.add(self.today);
        assert_eq!(
            self.cash,
            self.opening + a.flow() - self.distributions.map_or(0, |d| d.paid)
        );
        assert_eq!(self.inventory_cost(), a.purchases - a.materials);
        assert!(
            self.cash >= 0
                && self.staff.len() <= size.positions
                && self.max_attendance <= size.positions
        );
        assert!(self.lots.iter().map(|l| l.count).sum::<i64>() <= size.storage);
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Property {
    pub site: Id,
    pub size: usize,
    pub owner: Owner,
    pub generation: u64,
    pub fitted: usize,
    pub company: Option<Company>,
    pub rent: i64,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mind {
    pub contract: Option<Evidence>,
    pub notice: Option<Evidence>,
    pub retry: u64,
    pub heard: u64,
    pub market_retry: u64,
    #[serde(default)]
    pub labour_retry: u64,
    pub last: Option<Plan>,
    #[serde(default)]
    pub decision: Option<Personal>,
    pub outcome: String,
    pub visits: u64,
    pub refused: u64,
    pub shifts: u64,
    pub wages: i64,
    #[serde(default)]
    pub lessons: u64,
    #[serde(default)]
    pub mentor: Option<Id>,
    #[serde(default)]
    pub crafts: BTreeMap<Id, Craft>,
}
#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Policy {
    pub rotate_sales: bool,
    pub extra_reserve: bool,
    pub stagger_search: bool,
    pub meal_break: bool,
    pub apprentices: bool,
}
impl Policy {
    pub fn combined() -> Self {
        Self {
            rotate_sales: true,
            extra_reserve: false,
            stagger_search: true,
            meal_break: true,
            apprentices: true,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Town {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership: Option<OwnershipBook>,
    #[serde(default)]
    pub policy: Policy,
    #[serde(default)]
    next_seller: [usize; 12],
    #[serde(default)]
    pub breaks: u64,
    #[serde(default)]
    pub trained: u64,
    #[serde(default)]
    pub changed_trade: u64,
    #[serde(default)]
    pub community: bool,
    #[serde(default)]
    pub independent_labour: bool,
    #[serde(default)]
    pub support: i64,
    pub catalog: Catalog,
    pub properties: Vec<Property>,
    pub minds: Vec<Mind>,
    pub notices: Vec<Evidence>,
    pub listings: Vec<Proposal>,
    pub log: VecDeque<String>,
    pub omitted: u64,
    pub external: i64,
    pub conversions: i64,
    pub ended: u64,
    pub hired: u64,
    pub max_staff: usize,
    pub accounts: Account,
    day: u64,
}
fn owner_account<'a>(
    o: Owner,
    book: Option<&'a mut OwnershipBook>,
    people: &'a mut [Person],
    treasury: &'a mut i64,
) -> (Entity, &'a mut i64) {
    match o {
        Owner::Village => (Village, treasury),
        Owner::Family(i) if book.is_some() => {
            let h = people[i].home;
            (Entity::FamilyCapital(h), book.unwrap().account(h))
        }
        Owner::Individual(i) | Owner::Family(i) => (Resident(i), &mut people[i].coins),
    }
}
fn price(w: &World, g: Id) -> i64 {
    1 + i64::from(w.stock[g] < 50) + i64::from(w.stock[g] < 10)
}
fn quote(w: &World, b: &Trade) -> Quote {
    let g = good(&b.product);
    let n = w.people.len() as i64;
    let input = b.inputs.iter().map(|(s, k)| price(w, good(s)) * k).sum();
    let (unit, demand) = if b.export {
        w.boundary.as_ref().unwrap().buyers[g].map_or((1, 100), |mut o| {
            (i64::from(o.price), o.accept(w.clock.now, 100))
        })
    } else {
        (w.price(g), (n * 5 - w.stock[g]).max(0))
    };
    Quote {
        at: w.clock.now,
        price: unit,
        input,
        demand,
        on_sale: w.stock[g],
    }
}
impl Town {
    fn log(&mut self, t: u64, s: String) {
        if self.log.len() == 64 {
            self.log.pop_front();
            self.omitted += 1
        }
        self.log.push_back(format!("Day {} · {s}", t / DAY));
    }
    pub fn visual(&self, t: u64, site: Id) -> &str {
        self.properties
            .iter()
            .find(|p| p.site == site)
            .and_then(|p| p.company.as_ref())
            .map_or("vacant", |f| {
                if t < f.ready {
                    "converting"
                } else {
                    &self.catalog.businesses[f.kind].visual
                }
            })
    }
    // Archived property fixture. Live transfers validate both titles in World::convey.
    #[cfg(test)]
    fn transfer(&mut self, site: Id, from: Owner, to: Owner) -> bool {
        if self.ownership.is_some() {
            return false;
        }
        if matches!(to,Owner::Individual(i)|Owner::Family(i) if i>=self.minds.len()) {
            return false;
        }
        let Some(p) = self
            .properties
            .iter_mut()
            .find(|p| p.site == site && p.owner == from)
        else {
            return false;
        };
        p.owner = to;
        true
    }
    pub(crate) fn balances(&self, goods: &mut [i64; 12]) -> i64 {
        self.ownership
            .as_ref()
            .map_or(0, |o| o.funds().iter().sum::<i64>())
            + self
                .properties
                .iter()
                .filter_map(|p| p.company.as_ref())
                .map(|f| {
                    for (g, l) in f.lots.iter().enumerate() {
                        goods[g] += l.count
                    }
                    f.cash
                })
                .sum::<i64>()
    }
    fn seller(&self, g: Id) -> Option<usize> {
        let count = self.properties.len();
        let start = self.next_seller[g];
        let seller = self
            .properties
            .iter()
            .enumerate()
            .filter_map(|(j, p)| {
                let f = p.company.as_ref()?;
                if f.offered <= 0 || good(&self.catalog.businesses[f.kind].product) != g {
                    return None;
                }
                let rank = if self.policy.rotate_sales {
                    -(((j + count - start % count) % count) as i64)
                } else {
                    f.offered
                };
                Some((rank, j))
            })
            .max();
        seller.map(|(_, j)| j)
    }
    pub(crate) fn sale(&mut self, g: Id, n: i64) -> bool {
        if let Some(j) = self.seller(g) {
            self.properties[j].company.as_mut().unwrap().cash += n;
            self.receipt(g, j, n);
            true
        } else {
            false
        }
    }
    fn receipt(&mut self, g: Id, j: usize, n: i64) {
        let count = self.properties.len();
        if self.policy.rotate_sales {
            self.next_seller[g] = (j + 1) % count;
        }
        let f = self.properties[j].company.as_mut().unwrap();
        f.offered -= 1;
        f.today.sales += n;
        f.today.sold += 1;
    }
    pub(crate) fn checkout(
        mut town: Option<&mut Town>,
        ledger: &mut economy::Ledger,
        now: u64,
        treasury: &mut i64,
        stock: &mut i64,
        buyer: Entity,
        family: Option<(Id, &mut i64)>,
        coins: &mut i64,
        bag: &mut u32,
        g: Id,
        price: i64,
    ) -> bool {
        let seller = town.as_ref().and_then(|a| a.seller(g));
        let (owner, till) = if let Some(j) = seller {
            let p = &mut town.as_mut().unwrap().properties[j];
            (
                Business {
                    site: p.site,
                    generation: p.generation,
                },
                &mut p.company.as_mut().unwrap().cash,
            )
        } else {
            (Village, treasury)
        };

        // Preflight both legs before a restricted withdrawal. No callbacks or
        // scheduler steps intervene between the draw and purchase.
        if let Some((h, cash)) = family {
            let draw = price.min(*cash);
            if g != 0
                || price <= 0
                || *stock <= 0
                || *bag == u32::MAX
                || till.checked_add(price).is_none()
                || coins.checked_add(draw).is_none_or(|n| n < price)
            {
                return false;
            }
            ledger.cash(
                now,
                Reason::FoodDraw,
                Entity::Household(h),
                buyer,
                draw,
                cash,
                coins,
            );
        }
        if !ledger.post(
            now,
            Reason::Purchase,
            leg(buyer, owner, Coin, price, coins, till),
            Some(leg(owner, buyer, Good(g), 1, stock, bag)),
            None,
        ) {
            return false;
        }
        if let Some(j) = seller {
            town.unwrap().receipt(g, j, price);
        }
        true
    }
}
impl Town {
    pub fn matches_live_catalog(&self, boundary: &Boundary) -> bool {
        self.catalog.imports.as_ref().is_some_and(|imports| {
            imports.iter().all(|(g, price)| {
                GOODS
                    .iter()
                    .position(|&x| x == g)
                    .is_some_and(|i| boundary.suppliers[i].is_some_and(|o| o.price == *price))
            })
        }) && Catalog::parse(include_str!("../data/town.json")).as_ref() == Some(&self.catalog)
    }
    pub fn defined_industries(&self) -> bool {
        self.catalog.imports.is_some()
    }
    fn post(&mut self, t: u64) {
        self.notices.clear();
        for p in &self.properties {
            let Some(f) = &p.company else { continue };
            if f.ready > t || f.staff.len() >= f.positions {
                continue;
            }
            let b = &self.catalog.businesses[f.kind];
            self.notices.push(Evidence {
                at: t,
                site: p.site,
                generation: p.generation,
                source: Source::Notice,
                open: true,
                wage: b.wage,
                start: b.open * 60,
                end: b.close * 60,
                duration: b.minutes,
            });
        }
    }
    fn review(&mut self, w: &mut World, first: bool) {
        if let Some(imports) = &self.catalog.imports {
            for g in imports.keys() {
                w.restock(good(g), 150);
            }
        }
        let now = w.clock.now;
        self.day = now / DAY;
        self.listings.clear();
        let mut orders = Vec::new();
        for index in 0..self.properties.len() {
            let p = &mut self.properties[index];
            let size = &self.catalog.sizes[p.size];
            if let Some(mut f) = p.company.take() {
                if f.ready > now {
                    p.company = Some(f);
                    continue;
                }
                let b = &self.catalog.businesses[f.kind];
                let tr = b.terms(size);
                if !first {
                    self.accounts.add(f.today);
                    f.close_day();
                    // Retry only this incarnation's unpaid work before issuing
                    // new orders. A replacement tenant never inherits payroll.
                    let firm = Business {
                        site: p.site,
                        generation: p.generation,
                    };
                    f.settle_arrears(w, firm, &mut self.minds);
                    f.staff.retain(|&i| w.people[i].health > 0);
                    f.jobs.retain(|&i, (end, _)| {
                        *end >= now && f.staff.contains(&i) && w.people[i].activity == "work"
                    });
                    f.lessons.retain(|i, _| f.jobs.contains_key(i));
                    if w.people[f.manager].health <= 0 {
                        if let Some(next) = f.staff.first().copied() {
                            f.manager = next;
                        } else if self.ownership.is_some() {
                            if let Owner::Individual(i) | Owner::Family(i) = f.owner {
                                f.manager = i;
                            }
                        } else {
                            f.idle = 3;
                        }
                    }
                }
                // A renewed buyer can take yesterday's unsold goods. Only sell
                // the tenant's own lots, never the rest of communal inventory.
                if self.catalog.imports.is_some() && b.export && f.offered > 0 {
                    let g = good(&b.product);
                    let available = f.offered.min(w.stock[g]);
                    if available > 0 {
                        let (sold, paid) = w.export(
                            Business {
                                site: p.site,
                                generation: p.generation,
                            },
                            g,
                            available,
                            &mut f.cash,
                        );
                        f.offered -= sold;
                        f.today.sales += paid;
                        f.today.sold += sold;
                    }
                }
                let q = quote(w, b);
                // Pay only from closed accounts, after old wages and any actual sales.
                if let Some(o) = &mut self.ownership {
                    let firm = Business {
                        site: p.site,
                        generation: p.generation,
                    };
                    if b.export {
                        f.settle_arrears(w, firm, &mut self.minds);
                    }
                    if !first && self.day % 7 == 0 && w.people[f.manager].health > 0 {
                        f.distribute(w, firm, o, tr, q);
                    }
                }
                // Daily inspection refreshes the firm's register. The planning function
                // gets only the authorized copy and the market's published terms.
                f.inspect(now);
                // During a management vacancy the firm's standing rules can
                // keep existing offers open until a replacement or closure.
                // No dead resident is asked to read the books or make a draw.
                let mut book = f.book.unwrap();
                // A firm export quota overrides demand inferred from older sales.
                if self.catalog.imports.is_some() && b.export {
                    book.sold = 0;
                }
                let plan = budget(now, book, q, tr);
                f.margin = plan.margin;
                f.idle = if w.people[f.manager].health <= 0
                    || plan.margin <= 0
                    || f.cash < tr.overhead + f.rent + tr.wage
                {
                    f.idle + 1
                } else {
                    0
                };
                if f.jobs.is_empty() && (f.idle >= 3 || f.cash < tr.overhead + f.rent) {
                    let site = p.site;
                    let name = b.name.clone();
                    if let Some(o) = &mut self.ownership {
                        let firm = Business {
                            site: p.site,
                            generation: p.generation,
                        };
                        o.wind_up(w, firm, &mut f, &mut self.minds);
                    }
                    let (owner, account) = owner_account(
                        f.owner,
                        self.ownership.as_mut(),
                        &mut w.people,
                        &mut w.treasury,
                    );
                    let returned = f.cash;
                    w.ledger.cash(
                        now,
                        Reason::Closure,
                        Business {
                            site: p.site,
                            generation: p.generation,
                        },
                        owner,
                        returned,
                        &mut f.cash,
                        account,
                    );
                    for (g, l) in f.lots.iter_mut().enumerate() {
                        if l.count > 0 {
                            assert!(w.ledger.post(
                                now,
                                Reason::Closure,
                                leg(
                                    Business {
                                        site: p.site,
                                        generation: p.generation
                                    },
                                    Village,
                                    Good(g),
                                    l.count,
                                    &mut l.count,
                                    &mut w.stock[g]
                                ),
                                None,
                                None
                            ));
                        }
                    }
                    p.generation += 1;
                    self.ended += 1;
                    self.log(now,format!("{name} closed at site {site}. Cash returned to owner: {}. Last projected batch margin: {}.",returned,f.margin));
                } else {
                    if f.cash >= tr.overhead + f.rent {
                        let firm = Business {
                            site: p.site,
                            generation: p.generation,
                        };
                        if tr.overhead > 0 {
                            assert!(w.ledger.post(
                                now,
                                Reason::Overhead,
                                leg(firm, External, Coin, tr.overhead, &mut f.cash, Outside),
                                None,
                                None
                            ));
                        }
                        f.today.overhead += tr.overhead;
                        f.today.rent += f.rent;
                        self.external += tr.overhead;
                        if f.rent > 0 {
                            let (creditor, account) = owner_account(
                                p.owner,
                                self.ownership.as_mut(),
                                &mut w.people,
                                &mut w.treasury,
                            );
                            let claim = w.ledger.assess(
                                Contract {
                                    debtor: firm,
                                    creditor,
                                    established: f.ready,
                                    terms: Agreement::Lease { daily: f.rent },
                                },
                                now,
                            );
                            assert!(w.ledger.post(
                                now,
                                Reason::Rent,
                                leg(firm, creditor, Coin, f.rent, &mut f.cash, account),
                                None,
                                Some(claim)
                            ));
                        }
                    }
                    f.target = plan.batches;
                    f.left = plan.batches;
                    if first || f.positions < plan.positions || self.day % 7 == 0 {
                        f.positions = plan.positions;
                        while f.staff.len() > f.positions && f.jobs.is_empty() {
                            f.staff.pop();
                        }
                    }
                    if first {
                        for i in 1..w.people.len() {
                            if f.staff.len() >= f.positions {
                                break;
                            }
                            if w.people[i].job != good(&b.product)
                                || w.people[i].health == 0
                                || self.minds[i].contract.is_some()
                            {
                                continue;
                            }
                            f.staff.push(i);
                            self.minds[i].contract = Some(Evidence {
                                at: now,
                                site: p.site,
                                generation: p.generation,
                                source: Source::Contract,
                                open: true,
                                wage: b.wage,
                                start: b.open * 60,
                                end: b.close * 60,
                                duration: b.minutes,
                            });
                        }
                    }
                    // Submit dated orders. Higher affordable margins have priority.
                    for (s, &n) in &b.inputs {
                        let g = good(s);
                        let count = (plan.batches * n - book.materials[g]).max(0);
                        let ask = price(w, g);
                        if count > 0 {
                            orders.push((
                                g,
                                std::cmp::Reverse(ask + plan.margin / n),
                                index,
                                count,
                                ask,
                            ));
                        }
                    }
                    self.max_staff = self.max_staff.max(f.staff.len());
                    f.check(size);
                    p.company = Some(f);
                    continue;
                }
            }
            let p = &self.properties[index];
            let size = &self.catalog.sizes[p.size];
            for (kind, b) in self.catalog.businesses.iter().enumerate() {
                if p.size < b.minimum {
                    continue;
                }
                let tr = b.terms(size);
                let q = quote(w, b);
                let bills = tr.overhead + p.rent;
                let capital =
                    bills * if self.policy.extra_reserve { 3 } else { 1 } + 2 * (q.input + tr.wage);
                let daily = (q.demand / tr.units).min(tr.runs)
                    * (q.price * tr.units - q.input - tr.wage)
                    - tr.overhead
                    - p.rent;
                self.listings.push(Proposal {
                    at: now,
                    site: p.site,
                    generation: p.generation,
                    kind,
                    cost: if p.fitted == kind {
                        0
                    } else {
                        b.conversion * size.factor
                    },
                    rent: p.rent,
                    capital,
                    daily,
                });
            }
        }
        orders.sort_unstable();
        for (g, _, index, desired, ask) in orders {
            let p = &mut self.properties[index];
            let f = p.company.as_mut().unwrap();
            let b = &self.catalog.businesses[f.kind];
            let room =
                self.catalog.sizes[p.size].storage - f.lots.iter().map(|l| l.count).sum::<i64>();
            let count = desired
                .min(room)
                .min(w.stock[g])
                .min((f.cash - f.target * b.wage).max(0) / ask);
            if count == 0 {
                continue;
            }
            let firm = Business {
                site: p.site,
                generation: p.generation,
            };
            assert!(w.ledger.post(
                now,
                Reason::Inputs,
                leg(
                    firm,
                    Village,
                    Coin,
                    count * ask,
                    &mut f.cash,
                    &mut w.treasury
                ),
                Some(leg(
                    Village,
                    firm,
                    Good(g),
                    count,
                    &mut w.stock[g],
                    &mut f.lots[g].count
                )),
                None
            ));
            f.lots[g].value += count * ask;
            f.today.purchases += count * ask;
        }
        if let Some(o) = &mut self.ownership {
            o.share(w);
        }
        self.publish_funding(w);
        self.post(now);
    }
    fn sign(&mut self, w: &mut World, i: Id, offer: Proposal) -> bool {
        self.open_offer(w, i, offer, false)
    }
    fn open_offer(&mut self, w: &mut World, i: Id, offer: Proposal, sponsored: bool) -> bool {
        if sponsored && !self.can_sponsor(w, i, offer) {
            return false;
        }
        if !self.listings.contains(&offer)
            || w.clock.now < offer.at
            || w.clock.now - offer.at > DAY
            || w.people[i].health <= 0
            || w.people[i].site != 0
            || w.people[i].destination.is_some()
        {
            return false;
        }
        let Some(p) = self.properties.iter_mut().find(|p| {
            p.site == offer.site && p.generation == offer.generation && p.company.is_none()
        }) else {
            return false;
        };
        let b = &self.catalog.businesses[offer.kind];
        let cost = if p.fitted == offer.kind {
            0
        } else {
            b.conversion * self.catalog.sizes[p.size].factor
        };
        if cost != offer.cost
            || p.rent != offer.rent
            || p.size < b.minimum
            || (!sponsored && w.people[i].coins < cost + offer.capital)
        {
            return false;
        }
        let (payer, wallet) = if sponsored {
            (Village, &mut w.treasury)
        } else {
            (Resident(i), &mut w.people[i].coins)
        };
        let mut capital = 0;
        if cost > 0 {
            assert!(w.ledger.post(
                w.clock.now,
                Reason::Conversion,
                leg(payer, External, Coin, cost, &mut *wallet, Outside),
                None,
                None
            ));
        }
        w.ledger.cash(
            w.clock.now,
            if sponsored {
                Reason::PublicInvestment
            } else {
                Reason::Capital
            },
            payer,
            Business {
                site: p.site,
                generation: p.generation + 1,
            },
            offer.capital,
            &mut *wallet,
            &mut capital,
        );
        self.external += cost;
        self.conversions += cost;
        p.generation += 1;
        let days = if p.fitted == offer.kind { 0 } else { b.days };
        p.fitted = offer.kind;
        let ready = w.clock.now + days * DAY;
        p.company = Some(Company::new(
            offer.kind,
            if sponsored {
                Owner::Village
            } else {
                Owner::Individual(i)
            },
            i,
            capital,
            p.rent,
            ready,
        ));
        if let Some(o) = &mut self.ownership {
            if sponsored {
                o.register(w.clock.now);
            }
            self.listings.retain(|v| v.site != offer.site);
        }
        let action = if sponsored {
            "accepted village funding to manage"
        } else {
            "leased"
        };
        let msg = format!(
            "{} {action} site {} for a {}. Conversion cost {} coins and takes {} days.",
            w.people[i].name, offer.site, b.name, cost, days
        );
        self.log(w.clock.now, msg);
        true
    }
    fn finish(&mut self, w: &mut World, i: Id) {
        for p in &mut self.properties {
            let Some(f) = &mut p.company else { continue };
            let Some((until, contract)) = f.jobs.remove(&i) else {
                continue;
            };
            let lesson = f.lessons.remove(&i).filter(|(_, _, completed)| *completed);
            if w.work_block(i).is_some()
                || w.needs_cleaning(p.site)
                || w.clock.now != until
                || w.people[i].activity != "work"
                || w.people[i].site != p.site
                || w.people[i].health <= 0
            {
                continue;
            }
            let b = &self.catalog.businesses[f.kind];
            let g = good(&b.product);
            for (s, &n) in &b.inputs {
                let k = good(s);
                f.today.materials += f.lots[k].take(n);
                w.boundary.as_mut().unwrap().ingredients[k] += n;
            }
            let firm = Business {
                site: p.site,
                generation: p.generation,
            };
            let claim = w.ledger.assess(contract, until);
            let wage_paid = f.pay_wage(w, firm, claim, &mut self.minds);
            let skill = &mut w.production.as_mut().unwrap().workers[i].practice[g];
            let qty = (b.yield_units - i64::from(*skill < 12)).max(1);
            if self.policy.apprentices {
                for (teacher, end, confirmed) in f.lessons.values_mut() {
                    if *teacher == i && *end == until {
                        *confirmed = true;
                    }
                }
                let novice = *skill < 12;
                let m = &mut self.minds[i];
                let craft = m.crafts.entry(g).or_insert_with(|| Craft {
                    recent: *skill,
                    ..Default::default()
                });
                craft.learn(skill, w.clock.now, lesson.is_some());
                if let Some((teacher, _, _)) = lesson {
                    m.mentor = Some(teacher);
                    m.lessons += 1;
                }
                if novice && *skill >= 12 {
                    self.trained += 1;
                }
            } else {
                *skill = skill.saturating_add(1);
            }
            w.output[g] += qty as u64;
            w.stock[g] += qty;
            let (sold, paid) = if b.export {
                w.export(firm, g, qty, &mut f.cash)
            } else {
                (0, 0)
            };
            f.today.sales += paid;
            f.today.made += qty;
            f.today.sold += sold;
            f.today.shifts += 1;

            f.offered += qty - sold;
            let m = &mut self.minds[i];
            m.shifts += 1;

            m.outcome = format!("Made {qty} {} for {} coins", b.product, wage_paid);
        }
    }
    fn attend(&mut self, w: &mut World, i: Id, e: Evidence) -> bool {
        let t = w.clock.now;
        if w.people[i].site != e.site
            || w.people[i].destination.is_some()
            || w.work_block(i).is_some()
            || w.needs_cleaning(e.site)
        {
            return false;
        }
        let m = &mut self.minds[i];
        m.visits += 1;
        if let Some(p) = self
            .properties
            .iter_mut()
            .find(|p| p.site == e.site && p.generation == e.generation)
        {
            if let Some(f) = &mut p.company {
                let b = &self.catalog.businesses[f.kind];
                if t >= f.ready
                    && t % DAY >= b.open * 60
                    && t % DAY + b.minutes <= b.close * 60
                    && e.wage == b.wage
                    && !f.jobs.contains_key(&i)
                {
                    // Zach's decision: a position belongs to a worker even between
                    // batches or on an absent day. Shift scheduling requires an
                    // explicit design change before sharing any position.
                    if !f.staff.contains(&i) && m.contract.is_none() && f.staff.len() < f.positions
                    {
                        if good(&b.product) != w.people[i].job {
                            self.changed_trade += 1;
                        }
                        f.staff.push(i);
                        self.hired += 1;
                        if f.staff.len() == f.positions {
                            self.notices.retain(|x| x.site != p.site);
                        }
                        m.contract = Some(Evidence {
                            at: t,
                            source: Source::Contract,
                            start: b.open * 60,
                            end: b.close * 60,
                            duration: b.minutes,
                            ..e
                        });
                        m.notice = None;
                        self.max_staff = self.max_staff.max(f.staff.len());
                    }
                    if f.staff.contains(&i) {
                        let reserved = f.jobs.len() as i64;
                        if f.left > 0
                            && f.cash >= (reserved + 1) * b.wage
                            && b.inputs
                                .iter()
                                .all(|(s, n)| f.lots[good(s)].count >= (reserved + 1) * n)
                        {
                            if self.policy.apprentices {
                                let g = good(&b.product);
                                let workers = &w.production.as_ref().unwrap().workers;
                                if workers[i].practice[g] < 12 {
                                    if let Some((&teacher, &(end, _))) =
                                        f.jobs.iter().find(|&(&j, &(end, _))| {
                                            end >= t + 25
                                                && end <= t + b.minutes
                                                && workers[j].practice[g] >= 30
                                                && w.local(i, j)
                                                && w.people[j].activity == "work"
                                                && !f
                                                    .lessons
                                                    .values()
                                                    .any(|&(who, at, _)| who == j && at == end)
                                        })
                                    {
                                        f.lessons.insert(i, (teacher, end, false));
                                    }
                                }
                            }
                            // Lock the agreed wage before work begins. Only successful
                            // completion turns this ticket into a collectible debt.
                            let contract = Contract {
                                debtor: Business {
                                    site: p.site,
                                    generation: p.generation,
                                },
                                creditor: Resident(i),
                                established: t,
                                terms: Agreement::Work { wage: b.wage },
                            };
                            f.jobs.insert(i, (t + b.minutes, contract));
                            f.left -= 1;
                            if !f.attendance.contains(&i) {
                                f.attendance.push(i)
                            }
                            f.max_attendance = f.max_attendance.max(f.attendance.len());
                            m.outcome = format!("Assigned {} work at site {}", b.name, p.site);
                            w.schedule_task(i, "work", b.minutes);
                            return true;
                        }
                        m.outcome = "No funded batch with materials. Check again tomorrow.".into();
                        m.retry = (t / DAY + 1) * DAY;
                        return false;
                    }
                }
            }
        }
        m.contract = None;
        m.notice = Some(Evidence {
            at: t,
            source: Source::Visit,
            open: false,
            ..e
        });
        m.retry = t + DAY;
        m.refused += 1;
        m.outcome = "Visited the property. The position is no longer available.".into();
        false
    }
}
impl Town {
    #[cfg(test)]
    fn intention(&self, w: &World, i: Id) -> Plan {
        decide(self.personal(w, i))
    }
    fn personal(&self, w: &World, i: Id) -> Personal {
        let p = &w.people[i];
        let m = &self.minds[i];
        Personal {
            now: w.clock.now,
            hungry: p.hunger,
            fatigue: p.fatigue,
            food: p.inventory[0],
            cash: p.coins,
            family: w.member_home(i).is_some(),
            duty: m.contract,
            notice: m.notice,
            public_job: self.catalog.imports.is_none()
                && !self
                    .catalog
                    .businesses
                    .iter()
                    .any(|b| good(&b.product) == p.job),
            retry: m.retry,
            market_retry: m.market_retry,
            labour_retry: self.independent_labour.then_some(m.labour_retry),
        }
    }
    fn turn(&mut self, w: &mut World, i: Id) {
        let t = w.clock.now;
        let p = &w.people[i];
        let at = p.site;
        if at != 0
            && self.minds[i].contract.is_none()
            && self.minds[i].notice.is_none_or(|e| e.confidence(t) == 0)
        {
            // Only a direct reader can pass a posting on. Preserve the original date.
            if let Some((j, e)) = w.present[at]
                .iter()
                .copied()
                .filter(|&j| j != i && w.local(i, j) && w.people[j].activity != "sleep")
                .find_map(|j| {
                    self.minds[j]
                        .notice
                        .filter(|e| e.source == Source::Notice && e.confidence(t) == 100)
                        .map(|e| (j, e))
                })
            {
                self.minds[i].notice = Some(Evidence {
                    source: Source::Report(j),
                    ..e
                });
                self.minds[i].heard += 1;
            }
        }
        if at == 0 {
            let m = &mut self.minds[i];
            if m.contract.is_none() && t >= m.retry {
                m.notice = self.notices.iter().copied().max_by_key(|e| e.wage);
            }
            if !self
                .properties
                .iter()
                .any(|p| p.company.as_ref().is_some_and(|f| f.manager == i))
            {
                if let Some(o) = &mut self.ownership {
                    if self.listings.iter().any(|l| l.daily > 0) {
                        o.offers_seen += 1;
                        if self
                            .listings
                            .iter()
                            .any(|l| l.daily > 0 && l.cost + l.capital + 3 <= p.coins)
                        {
                            o.affordable += 1;
                        }
                        if !o.posted.is_empty() {
                            o.funding_views += 1;
                        }
                    }
                }
                if let Some(offer) = invest(t, p.coins, p.traits[0], &self.listings) {
                    self.sign(w, i, offer);
                } else if let Some(offer) = self.public_offer(w, i) {
                    self.open_offer(w, i, offer, true);
                }
            }
        }
        if at == 0 {
            w.order_service(i);
        }
        let p = &w.people[i];
        let job = p.job;
        let personal = self.personal(w, i);
        let plan = decide(personal);
        let m = &mut self.minds[i];
        m.last = Some(plan);
        m.decision = Some(personal);
        let dest = match plan {
            Plan::Attend(e) => e.site,
            Plan::Shop | Plan::Read => 0,
            Plan::Rest | Plan::Home => p.home,
            Plan::Supply => SITES[job],
            Plan::Eat => at,
        };
        if at != dest {
            let d = w.travel(i, dest);
            w.clock.add(t + d.max(1), i);
            return;
        }
        match plan {
            Plan::Attend(e) => {
                if !self.attend(w, i, e) {
                    w.schedule_task(i, "waiting for work", 60)
                }
            }
            Plan::Shop => {
                let price = w.price(0);
                if w.buy_at(i, 0, Some(self)) {
                    w.schedule_task(i, "market", 5)
                } else {
                    let m = &mut self.minds[i];
                    m.outcome = format!("Could not buy bread at {price} coins");
                    m.market_retry = t + 180;
                    w.schedule_task(i, "no food", 25)
                }
            }
            Plan::Eat => {
                w.people[i].inventory[0] -= 1;
                w.people[i].hunger = 0;
                w.boundary.as_mut().unwrap().meals += 1;
                w.schedule_task(i, "eat", 15)
            }
            Plan::Rest => w.schedule_task(i, "sleep", 90),
            Plan::Read => {
                if self.independent_labour {
                    m.labour_retry = t + if self.policy.stagger_search {
                        150 + draw(w.seed, t, i, 1110) % 61
                    } else {
                        180
                    };
                }
                // A notice-board visit can also consume a casual job. Do not
                // retry it early through the secondary search path.
                m.retry = m.retry.max(t + 180).max(m.labour_retry);
                if w.accept_service(i) {
                    m.outcome = "Accepted a funded local commission".into();
                    return;
                }
                if w.people[i].coins < 3 && w.job_open() {
                    let mut plan = w.planning.plans.remove(&i).unwrap_or_default();
                    w.pay_labour(i, &mut plan);
                    m.outcome = "Earned one coin at the market".into();
                    w.planning.plans.insert(i, plan);
                    // Keep the whole hour owed, plus a normal meal break.
                    if self.policy.meal_break
                        && w.people[i].hunger >= 120
                        && w.people[i].inventory[0] == 0
                        && w.buy_at(i, 0, Some(self))
                    {
                        w.people[i].inventory[0] -= 1;
                        w.people[i].hunger = 0;
                        w.boundary.as_mut().unwrap().meals += 1;
                        self.breaks += 1;
                        self.minds[i].outcome = "Bought bread before an hour of market work".into();
                        w.schedule_task(i, "market labour", 75)
                    } else {
                        w.schedule_task(i, "market labour", 60)
                    }
                } else {
                    w.schedule_task(i, "looking for work", 30)
                }
            }
            Plan::Supply => {
                let done = w.work(i);
                w.schedule_task(i, if done { "work" } else { "waiting for work" }, 90)
            }
            Plan::Home => w.schedule_task(i, "visit", 75),
        }
    }
}
impl World {
    pub fn start_archived_town(&mut self, board_price: u32) {
        self.open_town(
            board_price,
            Catalog::parse_research(include_str!("../data/town-research.json")).unwrap(),
        );
    }
    pub(crate) fn open_live_town(&mut self, board_price: u32) {
        self.open_town(
            board_price,
            Catalog::parse(include_str!("../data/town.json"))
                .expect("Every industry needs defined inputs and a source"),
        );
        let a = self.town.as_mut().unwrap();
        a.community = true;
        a.independent_labour = true;
        a.policy = Policy::combined();
    }
    fn open_town(&mut self, board_price: u32, catalog: Catalog) {
        assert!(self.town.is_none() && self.production.is_none() && self.body.is_some());
        self.inhabit("village");
        self.productive();
        self.boundary = Some(Box::default());
        self.boundary.as_mut().unwrap().buyers[1] =
            Some(Offer::new(None, board_price, DAY, 0, None));
        if let Some(imports) = &catalog.imports {
            for (g, &price) in imports {
                self.boundary.as_mut().unwrap().suppliers[good(g)] =
                    Some(Offer::new(None, price, DAY, 0, None));
            }
        }
        self.install_town(catalog);
    }
    fn install_town(&mut self, catalog: Catalog) {
        let mut town = Town {
            ownership: None,
            policy: Policy::default(),
            next_seller: [0; 12],
            breaks: 0,
            trained: 0,
            changed_trade: 0,
            catalog,
            community: false,
            independent_labour: false,
            support: 0,
            properties: vec![],
            minds: vec![Mind::default(); self.people.len()],
            notices: vec![],
            listings: vec![],
            log: VecDeque::new(),
            omitted: 0,
            external: 0,
            conversions: 0,
            ended: 0,
            hired: 0,
            max_staff: 0,
            accounts: Account::default(),
            day: self.clock.now / DAY,
        };
        for &(kind, site, size) in &town.catalog.openings {
            assert!(size >= town.catalog.businesses[kind].minimum && size < 3);
            let mut capital = 0;
            self.ledger.cash(
                self.clock.now,
                Reason::Capital,
                Village,
                Business {
                    site,
                    generation: 1,
                },
                self.treasury.min(300),
                &mut self.treasury,
                &mut capital,
            );
            let manager = (1..self.people.len())
                .find(|&i| self.people[i].job == good(&town.catalog.businesses[kind].product))
                .unwrap_or(1);
            town.properties.push(Property {
                site,
                size,
                owner: Owner::Village,
                generation: 1,
                fitted: kind,
                company: Some(Company::new(
                    kind,
                    Owner::Village,
                    manager,
                    capital,
                    0,
                    self.clock.now,
                )),
                rent: 1,
            });
        }
        town.review(self, true);
        self.town = Some(Box::new(town));
    }
    pub fn start_archived_integrated_town(&mut self, price: u32) {
        self.start_archived_town(price);
        let a = self.town.as_mut().unwrap();
        a.community = true;
        a.independent_labour = true;
    }
    pub(crate) fn settle_town(&mut self, i: Id) {
        let mut a = self.town.take().unwrap();
        if a.day != self.clock.now / DAY {
            a.review(self, false)
        }
        a.finish(self, i);
        self.town = Some(a);
    }
    pub(crate) fn town_turn(&mut self, i: Id) {
        let mut town = self.town.take().unwrap();
        town.turn(self, i);
        self.town = Some(town)
    }
}

#[cfg(test)]
mod tests;
