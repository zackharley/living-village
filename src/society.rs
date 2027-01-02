//! Additional rules enabled only for the living village and matched trials.
use super::*;
use economy::{
    Asset::{Coin, Good},
    Contract,
    Entity::{External, Household, Relief, Resident, Village},
    Reason,
    Store::Outside,
    Terms, leg,
};
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Society {
    #[serde(default)]
    pub care: Care,
    pub provisions: Vec<bool>,
    pub purchased_at: Vec<u64>,
    pub last_haul: u64,
    pub disabled_risk: bool,
    pub aid: u64,
    pub donated: u64,
    pub next_help: u64,
    pub policy: u8,
    pub bought: u64,
    pub paid: i64,

    pub hearings: u64,
    pub repaid: u64,
    pub dismissed: u64,
    pub resolved: VecDeque<u64>,
    pub orders: VecDeque<(Id, Id, u64)>,
    pub dropped: u64,

    pub reeve: Option<Id>,
    pub dues: Vec<u64>,
    pub fund: i64,
    pub taxes: i64,
    pub elections: u64,
    pub next_office: u64,
    pub reserve: u32,

    pub training: Vec<Option<(Id, u64)>>,
    pub trainees: u64,
    pub burials: u64,
    pub hired: u64,
    pub hires: [u64; 12],

    pub flour_waiting: i64,
    pub wood_waiting: i64,
    pub shipments: u64,
    pub imports: i64,
    pub last_cart: u64,
    pub closed_until: u64,
    pub failed_harvest: u64,
    pub delivered: i64,

    pub permit: Option<(Id, Id, u64)>,

    pub debts: Vec<Option<Promise>>,
    pub issued: u64,
    pub returned: u64,
    pub late: u64,

    pub families: Vec<House>,
    pub pantries: Vec<u32>,
    pub shared: u64,

    pub start: u64,
    pub shock: String,
    pub notes: Vec<String>,
    pub reconsidered: u64,
    pub known_reporters: Vec<BTreeSet<Id>>,
}
impl World {
    pub fn settle(&mut self, shock: &str) {
        if shock == "winter" {
            self.stock[0] = self.stock[0].min(40);
            self.stock[3] = 0;
            self.stock[4] = self.stock[4].min(10);
        }
        self.society = Some(Society {
            provisions: vec![false; self.people.len()],
            purchased_at: vec![0; self.people.len()],
            policy: 2,

            reeve: (1..self.people.len())
                .find(|&j| self.people[j].job == 9 && self.people[j].health > 0),
            dues: vec![0; self.people.len()],

            training: vec![None; self.people.len()],

            closed_until: if shock == "mill" {
                self.clock.now + 7 * DAY
            } else {
                0
            },
            failed_harvest: if matches!(shock, "winter" | "buffered") {
                self.clock.now + 7 * DAY
            } else {
                0
            },

            debts: vec![None; self.people.len()],

            families: (0..self.people.len())
                .map(|i| {
                    let head = (1..self.people.len())
                        .find(|&j| self.people[j].home == self.people[i].home)
                        .unwrap_or(i);
                    if i == 0 || i == head {
                        House::Head
                    } else if self.people[i].age <= 20 || self.people[i].age >= 62 {
                        House::Dependent(head)
                    } else if draw(self.seed, 0, i, 912) % 3 == 0 {
                        House::Lodger
                    } else {
                        House::Kin(head)
                    }
                })
                .collect(),
            pantries: vec![0; self.places.len()],

            start: self.clock.now,
            shock: shock.into(),
            notes: vec![String::new(); self.people.len()],
            known_reporters: vec![BTreeSet::new(); self.people.len()],
            ..Default::default()
        });
    }
    pub(crate) fn community(&mut self, i: Id) {
        if self.society.is_none() || i == 0 || self.people[i].destination.is_some() {
            return;
        }

        if self.living() {
            self.follow_up(i);
            if self.town.is_none()
                && self.people[i].job == 1
                && self.people[i].site != 1
                && !self.plane_right(i)
                && self.local(i, self.plane.owner)
                && self.work_block(i).is_none()
            {
                self.permission(i);
            }
        }
        if self.living_book().is_none_or(|b| b.sharing) {
            self.home_store(i);
        }

        self.family_help(i);
        self.agreements(i);

        // Town firms buy their own inputs and sign their own staff.
        if self.town.is_none() {
            if self.people[i].site == 0 {
                self.cart();
            }
            self.rebuild(i);
        }

        self.office(i);

        self.hearing(i);

        self.relief(i);
    }
    pub fn exposure(&self, i: Id, j: Id) -> i32 {
        let Some(s) = &self.society else { return 0 };
        if s.disabled_risk {
            return 0;
        }
        let p = &self.people[i];
        (1..self.people.len())
            .filter(|&k| {
                k != i
                    && k != j
                    && self.people[k].activity != "sleep"
                    && self.local(i, k)
                    && self.local(k, j)
            })
            .map(|k| {
                let friendship = p
                    .ties
                    .iter()
                    .find(|x| x.other == k)
                    .map_or(0, |x| x.affection.max(0) / 12);
                2 + friendship
                    + 18 * i32::from(p.employer == Some(k))
                    + 10 * i32::from(s.known_reporters[i].contains(&k))
            })
            .sum::<i32>()
            .min(55)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum House {
    Head,
    Kin(Id),
    Dependent(Id),
    Lodger,
}
impl World {
    fn home_store(&mut self, i: Id) {
        self.provision(i);
        let member = self.member_home(i).is_some();
        let s = self.society.as_ref().unwrap();
        let t = self.clock.now;
        let p = &self.people[i];
        if p.site == 0
            && !member
            && s.families[i] == House::Head
            && t >= s.purchased_at[i] + DAY
            && !s.provisions[i]
            && p.coins >= 3 * self.price(0)
            && p.hunger < 60
            && self.stock[0] > 50
            && self.buy(i, 0)
        {
            self.people[i].inventory[0] -= 1;
            let s = self.society.as_mut().unwrap();
            s.provisions[i] = true;
            s.purchased_at[i] = t;
            self.record(i, None, "packed household loaf", &[]);
        }
        let p = &mut self.people[i];
        let h = p.home;
        let s = self.society.as_mut().unwrap();
        if p.site != h || s.families[i] == House::Lodger {
            return;
        }
        if s.provisions[i] && s.pantries[h] < 3 {
            let mut packed = u32::from(s.provisions[i]);
            assert!(self.ledger.post(
                t,
                Reason::Pantry,
                leg(
                    Resident(i),
                    Household(h),
                    Good(0),
                    1,
                    &mut packed,
                    &mut s.pantries[h]
                ),
                None,
                None
            ));
            s.provisions[i] = packed > 0;
        }
        if p.inventory[0] == 0 && p.hunger >= 55 && s.pantries[h] > 0 {
            assert!(self.ledger.post(
                t,
                Reason::Pantry,
                leg(
                    Household(h),
                    Resident(i),
                    Good(0),
                    1,
                    &mut s.pantries[h],
                    &mut p.inventory[0]
                ),
                None,
                None
            ));
            s.shared += 1;
            s.notes[i] = "Took a household loaf".into();
            self.record(i, None, "pantry draw", &[]);
        } else if p.inventory[0] > 0
            && ((member && p.hunger < 55) || (p.hunger < 45 && p.traits[5] > 40))
            && s.pantries[h] < 2
            && (member || !matches!(s.families[i], House::Dependent(_)))
        {
            assert!(self.ledger.post(
                t,
                Reason::Pantry,
                leg(
                    Resident(i),
                    Household(h),
                    Good(0),
                    1,
                    &mut p.inventory[0],
                    &mut s.pantries[h]
                ),
                None,
                None
            ));
            s.notes[i] = "Left bread at home".into();
            self.record(i, None, "pantry deposit", &[]);
        }
    }
    pub fn conversation(&self, i: Id) -> String {
        let s = self.society.as_ref().unwrap();
        let p = &self.people[i];
        if s.care.active {
            if let Some(&v) = s
                .care
                .delegation
                .ceremonies
                .get(&i)
                .filter(|_| matches!(p.activity.as_str(), "conducting burial" | "lay burial"))
            {
                return format!("I’m burying {}.", self.people[v].name);
            }
            if let Some(&(v, _)) = s.care.transit.get(&i) {
                return format!("I’m taking {} to the chapel.", self.people[v].name);
            }
            if let Some(&(v, _)) = s.care.duty.get(&i) {
                return format!("I’m going to look for {}’s body.", self.people[v].name);
            }
            if let Some(&(j, end, _)) = s.care.help.get(&i) {
                if end > self.clock.now {
                    return format!(
                        "{} asked me for bread. I’ll try to help when we meet.",
                        self.people[j].name
                    );
                }
            }
        }
        let who = match s.families[i] {
            House::Head => "I keep this household".into(),
            House::Kin(h) => format!("I am kin to {}", self.people[h].name),
            House::Dependent(h) => format!("I depend on {}", self.people[h].name),
            House::Lodger => "I rent a room".into(),
        };
        format!(
            "{who} at {}. {} {}",
            self.places[p.home],
            if p.hunger >= 100 && p.coins == 0 {
                "I cannot afford bread."
            } else if p.employer.is_some() {
                "I have an employer."
            } else {
                ""
            },
            s.notes[i]
        )
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Promise {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<u64>,
    pub lender: Id,
    pub tool: bool,
    pub due: u64,
    pub overdue: bool,
}
impl World {
    pub fn offer_loan(&mut self, l: Id, b: Id, tool: bool) -> bool {
        if l == b
            || l >= self.people.len()
            || b >= self.people.len()
            || b == 0
            || !self.local(l, b)
            || self.people[b].activity == "sleep"
            || self.avoid(b, l).is_some()
        {
            return false;
        }
        let Some(s) = &mut self.society else {
            return false;
        };
        if s.debts[b].is_some()
            || self.people[l]
                .ties
                .iter()
                .any(|x| x.other == b && x.resentment > 45)
        {
            return false;
        }
        if tool {
            if self.people[l].inventory[9] == 0 || !matches!(self.people[b].job, 1 | 2 | 3 | 4) {
                return false;
            }
        } else {
            if self.people[l].coins <= 0 || self.people[b].coins > 3 {
                return false;
            }
        }
        let asset = if tool { Good(9) } else { Coin };
        if !self.ledger.between(
            self.clock.now,
            Reason::Loan,
            &mut self.people,
            l,
            b,
            asset,
            1,
            None,
        ) {
            return false;
        }
        let claim = (!self.ledger.inactive()).then(|| {
            self.ledger.assess(
                Contract {
                    debtor: Resident(b),
                    creditor: Resident(l),
                    established: self.clock.now,
                    terms: Terms::Borrow { asset },
                },
                self.clock.now + DAY,
            )
        });
        s.issued += 1;
        s.debts[b] = Some(Promise {
            claim,
            lender: l,
            tool,
            due: self.clock.now + DAY,
            overdue: false,
        });
        s.notes[b] = format!(
            "I owe {} {} tomorrow",
            self.people[l].name,
            if tool { "a tool" } else { "one coin" }
        );
        self.record(l, Some(b), "loan accepted", &[]);
        true
    }
    fn agreements(&mut self, i: Id) {
        let t = self.clock.now;
        if let Some(d) = self.society.as_ref().unwrap().debts[i] {
            let l = d.lender;
            if self.local(i, l)
                && t + 720 >= d.due
                && if d.tool {
                    self.people[i].inventory[9] > 0
                } else {
                    self.people[i].coins > 0
                }
            {
                if i != l
                    && !self.ledger.between(
                        t,
                        Reason::Repayment,
                        &mut self.people,
                        i,
                        l,
                        if d.tool { Good(9) } else { Coin },
                        1,
                        d.claim,
                    )
                {
                    return;
                }
                let s = self.society.as_mut().unwrap();
                s.debts[i] = None;
                s.returned += 1;
                s.notes[i] = format!("I repaid {}", self.people[l].name);
                let link = self.people[l].tie(i);
                link.trust = (link.trust + 5).min(100);
                self.record(i, Some(l), "loan returned", &[]);
            } else if !d.overdue && t >= d.due {
                let s = self.society.as_mut().unwrap();
                s.debts[i].as_mut().unwrap().overdue = true;
                s.late += 1;
                s.notes[i] = "I missed a repayment".into();
                let link = self.people[l].tie(i);
                link.resentment = (link.resentment + 15).min(100);
                self.record(i, Some(l), "overdue", &[]);
            }
        } else if self.people[i].coins == 0 && self.people[i].hunger >= 80 {
            if let Some(j) = self.people[i]
                .ties
                .iter()
                .find(|x| x.other > 0 && x.trust >= 60 && self.local(i, x.other))
                .map(|x| x.other)
            {
                if self.people[j].coins >= 5
                    && self.people[j].activity != "sleep"
                    && self.people[j].traits[2] >= 40
                {
                    self.offer_loan(j, i, false);
                }
            }
        }
    }
}

impl World {
    pub fn plane_right(&self, i: Id) -> bool {
        let owner = self.plane.owner;
        self.society.as_ref().is_none_or(|s| {
            i == owner
                || self.people[i].employer == Some(owner)
                || s.permit
                    .is_some_and(|(o, b, end)| o == owner && b == i && end > self.clock.now)
        })
    }
    pub fn permission(&mut self, i: Id) -> bool {
        let o = self.plane.owner;
        if i == o
            || !self.local(i, o)
            || self.avoid(o, i).is_some()
            || self.people[o].activity == "sleep"
            || self.people[o]
                .ties
                .iter()
                .any(|x| x.other == i && x.trust < 25)
        {
            return false;
        }
        let Some(s) = &mut self.society else {
            return false;
        };
        if s.permit
            .is_some_and(|(owner, b, end)| owner == o && b != i && end > self.clock.now)
        {
            return false;
        }
        s.permit = Some((
            o,
            i,
            self.clock.now
                + if s.care.active && self.people[o].job != 1 {
                    DAY
                } else {
                    360
                },
        ));
        self.record(o, Some(i), "plane permission", &[]);
        true
    }
}

impl World {
    fn cart(&mut self) {
        let interval = self.living_book().map_or(180, |b| b.cart_interval);
        let s = self.society.as_mut().unwrap();
        if s.last_cart + interval > self.clock.now {
            return;
        }
        s.last_cart = self.clock.now;
        s.shipments += 1;
        for g in [4, 7] {
            let s = self.society.as_ref().unwrap();
            let store = if g == 4 {
                s.flour_waiting
            } else {
                s.wood_waiting
            };
            let units = self.purchase_input(g, self.stock[g].min(10).min((32 - store).max(0)));
            self.stock[g] -= units;
            let s = self.society.as_mut().unwrap();
            if g == 4 {
                s.flour_waiting += units;
            } else {
                s.wood_waiting += units;
            }
            s.delivered += units;
        }
    }
    pub(crate) fn inputs(&mut self, job: Id) -> bool {
        let Some(s) = &mut self.society else {
            return true;
        };
        match job {
            0 => {
                if s.flour_waiting < 1 || s.wood_waiting < 1 {
                    return false;
                }
                s.flour_waiting -= 1;
                s.wood_waiting -= 1;
                if let Some(b) = &mut self.boundary {
                    b.ingredients[4] += 1;
                    b.ingredients[7] += 1;
                }
            }
            4 => {
                if self.clock.now < s.closed_until || self.stock[3] < 1 {
                    return false;
                }
                self.stock[3] -= 1;
                if let Some(b) = &mut self.boundary {
                    b.ingredients[3] += 1;
                }
            }
            3 if self.clock.now < s.failed_harvest => return false,
            _ => (),
        }
        true
    }
    pub fn haul(&mut self) -> bool {
        if self.society.is_none()
            || self.people[0].site != 0
            || self.treasury < 1
            || self.stock[4] + self.stock[7] == 0
        {
            return false;
        }
        let s = self.society.as_mut().unwrap();
        if s.last_haul + 60 > self.clock.now {
            return false;
        }
        let Some(g) = [4, 7].into_iter().find(|&g| {
            self.stock[g] > 0
                && if g == 4 {
                    s.flour_waiting < 32
                } else {
                    s.wood_waiting < 32
                }
        }) else {
            return false;
        };
        if self.purchase_input(g, 1) == 0 {
            return false;
        }
        let s = self.society.as_mut().unwrap();
        self.stock[g] -= 1;
        if g == 4 {
            s.flour_waiting += 1
        } else {
            s.wood_waiting += 1
        }
        s.last_haul = self.clock.now;
        s.delivered += 1;
        self.ledger.cash(
            self.clock.now,
            Reason::Casual,
            Village,
            Resident(0),
            1,
            &mut self.treasury,
            &mut self.people[0].coins,
        );
        self.record(0, None, "paid delivery", &[]);
        true
    }
}

impl World {
    fn rebuild(&mut self, i: Id) {
        let t = self.clock.now;
        let p = &self.people[i];
        let site = p.site;
        if let Some((job, end)) = self.society.as_ref().unwrap().training[i] {
            if self.practice_required(job) {
                return;
            }
            if t >= end && site == SITES[job] {
                self.society.as_mut().unwrap().training[i] = None;
                self.record(i, None, "training complete", &[]);
            }
            return;
        }
        if let Some(b) = self.bodies.iter().find(|b| {
            !self.living()
                && b.site == site
                && !b.hidden
                && !b.cleared
                && b.found_at.is_some_and(|a| t >= a + DAY)
                && self.reports.iter().any(|r| r.1 == b.victim)
        }) {
            let v = b.victim;
            if self.work_block(i).is_none_or(|why| why.contains("body")) && self.clear_scene(v) {
                self.record(i, Some(v), "burial", &[]);
            }
        }
        if self.living_book().is_none_or(|b| !b.careers)
            && site == 0
            && matches!(self.people[i].job, 5 | 6 | 10 | 11)
            && self.people[i].traits[6] >= 45
        {
            let s = self.society.as_mut().unwrap();
            if let Some(job) = [3, 4, 7, 0]
                .into_iter()
                .find(|&job| self.stock[job] < 15 && s.hires[job] + DAY * 2 <= t)
            {
                s.hires[job] = t;
                s.training[i] = Some((job, t + 360));
                s.trainees += 1;
                s.notes[i] = format!("Training as a {}", JOBS[job]);
                self.people[i].job = job;
                self.people[i].employer = None;
                self.record(i, None, "apprenticeship", &[]);
            }
        }
        if self.people[i].job == 1 && self.people[i].employer.is_none() && self.hiring(i) {
            let o = self.plane.owner;
            if o != i
                && o != 0
                && self.local(i, o)
                && self.people[o].activity != "sleep"
                && self.avoid(o, i).is_none()
                && !self.people[o]
                    .ties
                    .iter()
                    .any(|x| x.other == i && x.resentment > 40)
            {
                self.people[i].employer = Some(o);
                self.society.as_mut().unwrap().hired += 1;
                self.record(i, Some(o), "joined workshop", &[]);
            }
        }
    }
}

impl World {
    fn office(&mut self, i: Id) {
        let t = self.clock.now;
        let s = self.society.as_mut().unwrap();
        if self.people[i].site != 10 {
            return;
        }
        if s.reeve.is_none_or(|r| self.people[r].health == 0)
            && t >= s.next_office
            && (self.people[i].job == 9 || self.people[i].traits[0] > 60)
        {
            s.reeve = Some(i);
            s.elections += 1;
            self.record(i, None, "took office", &[]);
            return;
        }
        let Some(r) = s.reeve else { return };
        if i == r || !self.local(i, r) || self.people[r].activity == "sleep" {
            return;
        }
        let s = self.society.as_mut().unwrap();
        if self.people[i].coins >= 12 && t >= s.dues[i] && t >= s.next_office {
            s.dues[i] = t + DAY * 7;
            s.next_office = t + 15;
            self.ledger.cash(
                t,
                Reason::Dues,
                Resident(i),
                Relief,
                1,
                &mut self.people[i].coins,
                &mut s.fund,
            );
            s.taxes += 1;
            self.record(r, Some(i), "dues collected", &[]);
        }
    }
}

impl World {
    fn hearing(&mut self, i: Id) {
        if self.people[i].site != 10 {
            return;
        }
        let t = self.clock.now;
        let s = self.society.as_ref().unwrap();
        let Some(r) = s.reeve else { return };
        if t < s.next_office || !self.local(r, i) || self.people[r].activity == "sleep" {
            return;
        }
        if let Some(n) = s
            .orders
            .iter()
            .position(|&(a, v, _)| a == i && self.people[v].health > 0 && self.people[a].coins > 1)
        {
            let s = self.society.as_mut().unwrap();
            let (_, v, c) = s.orders.remove(n).unwrap();
            assert!(self.ledger.between(
                t,
                Reason::Restitution,
                &mut self.people,
                i,
                v,
                Coin,
                1,
                None
            ));
            s.repaid += 1;
            s.next_office = t + 30;
            s.notes[i] = format!("I paid restitution to {}", self.people[v].name);
            self.record(i, Some(v), "restitution", &[c]);
            return;
        }
        let Some(court) = &self.justice else { return };
        let Some(a) = court.docket.iter().find(|a| {
            a.suspect == i
                && i != r
                && a.victim != r
                && t >= a.at + 180
                && !s.resolved.contains(&a.incident)
        }) else {
            return;
        };
        let supported = court.docket.iter().any(|b| {
            b.incident == a.incident
                && b.source != a.source
                && b.victim == a.victim
                && b.suspect == i
        });
        if !supported && t < a.at + DAY {
            return;
        }
        let (v, c) = (a.victim, a.incident);
        let s = self.society.as_mut().unwrap();
        if s.resolved.len() >= 128 {
            s.resolved.pop_front();
            s.dropped += 1;
        }
        s.resolved.push_back(c);
        s.hearings += 1;
        s.next_office = t + 60;
        if supported && self.people[v].health > 0 {
            if s.orders.len() == 64 {
                s.orders.pop_front();
                s.dropped += 1;
            }
            s.orders.push_back((i, v, c));
            s.notes[i] = "The Hall ordered me to pay one coin".into();
            self.record(r, Some(i), "restitution ordered", &[c]);
        } else {
            s.dismissed += 1;
            s.notes[i] = "The Hall closed my case".into();
            self.record(r, Some(i), "case closed", &[c]);
        }
    }
}

impl World {
    pub fn donate(&mut self, i: Id) -> bool {
        let Some(s) = &mut self.society else {
            return false;
        };
        let p = &mut self.people[i];
        if p.site != 0 || p.destination.is_some() || p.health == 0 || p.inventory[0] == 0 {
            return false;
        }
        if !self.ledger.post(
            self.clock.now,
            Reason::Gift,
            leg(
                Resident(i),
                Relief,
                Good(0),
                1,
                &mut p.inventory[0],
                &mut s.reserve,
            ),
            None,
            None,
        ) {
            return false;
        }
        s.donated += 1;
        self.record(i, None, "donated bread", &[]);
        true
    }
    fn relief(&mut self, i: Id) {
        let price = self.price(0);
        if self.people[i].site != 0 {
            return;
        }
        let t = self.clock.now;
        let s = self.society.as_mut().unwrap();
        if s.policy != 0
            && s.care.active
            && s.reserve == 0
            && s.fund >= price
            && t >= s.care.relief_due
            && self.stock[0] > 20
        {
            let town = self.town.as_deref_mut();
            assert!(town::Town::checkout(
                town,
                &mut self.ledger,
                t,
                &mut self.treasury,
                &mut self.stock[0],
                Relief,
                None,
                &mut s.fund,
                &mut s.reserve,
                0,
                price
            ));
            s.paid += price;
            s.bought += 1;
            s.care.relief_due = t + 120;
            if self.town.is_none() {
                self.bakery_sale(price);
            }
            self.record(i, None, "market bought relief loaf", &[]);
        }
        let s = self.society.as_mut().unwrap();
        if s.policy == 0 {
            return;
        }
        let p = &mut self.people[i];
        if s.reserve > 0 && p.inventory[0] == 0 && p.hunger >= 110 && t >= s.next_help {
            assert!(self.ledger.post(
                t,
                Reason::Relief,
                leg(
                    Relief,
                    Resident(i),
                    Good(0),
                    1,
                    &mut s.reserve,
                    &mut p.inventory[0]
                ),
                None,
                None
            ));
            s.aid += 1;
            s.next_help = t + 10;
            s.notes[i] = "I received a loaf from the village store".into();
            self.record(i, None, "relief loaf", &[]);
            return;
        }
        if p.inventory[0] > 0
            && p.hunger < 45
            && p.traits[2] > 75
            && s.reserve < 8
            && self.stock[0] < 20
            && p.coins >= 6
        {
            self.donate(i);
            return;
        }
        if s.reeve != Some(i) || t < s.next_office || s.fund < 1 || s.reserve >= 8 {
            return;
        }
        if self.stock[0] > 20 && s.fund >= self.price(0) {
            let price = self.price(0);
            let s = self.society.as_mut().unwrap();
            let town = self.town.as_deref_mut();
            assert!(town::Town::checkout(
                town,
                &mut self.ledger,
                t,
                &mut self.treasury,
                &mut self.stock[0],
                Relief,
                None,
                &mut s.fund,
                &mut s.reserve,
                0,
                price
            ));
            s.paid += price;
            s.bought += 1;
            s.next_office = t + 60;
            if self.town.is_none() {
                self.bakery_sale(price);
            }
            self.record(i, None, "stocked relief", &[]);
        } else {
            let s = self.society.as_mut().unwrap();
            if self
                .boundary
                .as_ref()
                .is_none_or(|b| b.suppliers[0].is_none())
                && s.policy == 2
                && s.fund >= 3
                && self.stock[0] < 5
                && s.shock != "famine"
            {
                assert!(self.ledger.post(
                    t,
                    Reason::Import,
                    leg(Relief, External, Coin, 3, &mut s.fund, Outside),
                    Some(leg(External, Relief, Good(0), 2, Outside, &mut s.reserve)),
                    None
                ));
                s.paid += 3;
                s.imports += 2;
                s.next_office = t + 360;
                self.record(i, None, "imported bread", &[]);
            }
        }
    }
}
impl World {
    pub fn testify(&mut self) -> bool {
        self.society.is_some() && self.complain(0)
    }
    pub fn hall_visit(&mut self) -> String {
        if self.people[0].site != 10 || self.society.is_none() {
            return "Visit the Hall first".into();
        }
        self.hearing(0);
        let s = self.society.as_ref().unwrap();
        format!(
            "{} · Village fund {} · {} open orders. {}",
            s.reeve.map_or("Office vacant".to_string(), |i| format!(
                "Reeve {}",
                self.people[i].name
            )),
            s.fund,
            s.orders.len(),
            s.notes[0]
        )
    }
    pub fn local_news(&self) -> String {
        let Some(s) = &self.society else {
            return String::new();
        };
        match self.people[0].site {
            0 => format!(
                "Market · {} loaves at {} coins · {} in relief",
                self.stock[0],
                self.price(0),
                s.reserve
            ),
            1 if self.town.is_some() => format!(
                "Market Street · {}",
                self.town.as_ref().unwrap().visual(self.clock.now, 1)
            ),
            1 => format!(
                "Workshop · Plane owned by {} · {}",
                self.people[self.plane.owner].name,
                if self.needs_cleaning(1) {
                    "Cleaning needed"
                } else if self
                    .bodies
                    .iter()
                    .any(|b| b.site == 1 && !b.cleared && !b.hidden)
                {
                    "Scene still closed"
                } else {
                    "Bench accessible"
                }
            ),
            8 if s.care.delegation.active => format!(
                "Chapel · {} awaiting burial",
                s.care
                    .removed
                    .keys()
                    .filter(|v| !s.care.buried.contains(*v))
                    .count()
            ),
            10 => format!("Hall · {} coins in dues · {} judgments", s.fund, s.hearings),
            _ => String::new(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn opening() -> World {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.settle("village");
        w
    }
    #[test]
    fn risk_uses_visible_witnesses_only() {
        let mut w = opening();
        for j in 1..=4 {
            w.place(j, 0);
            w.people[j].activity = "visit".into();
        }
        let a = w.exposure(2, 3);
        w.people[3].inventory[0] = 500;
        assert_eq!(a, w.exposure(2, 3));
        w.society.as_mut().unwrap().known_reporters[2].insert(1);
        assert!(w.exposure(2, 3) >= a);
        w.place(1, 10);
        assert!(w.exposure(2, 3) < a);
    }
    #[test]
    fn a_loan_cannot_duplicate_tools() {
        let mut w = opening();
        let before = w.people[0].inventory[9];
        assert!(w.offer_loan(0, 1, true));
        assert!(!w.offer_loan(0, 1, true));
        assert_eq!(w.people[0].inventory[9] + 1, before);
        w.clock.now += DAY;
        w.agreements(1);
        w.agreements(1);
        assert_eq!(w.people[0].inventory[9], before);
        assert_eq!(w.society.as_ref().unwrap().returned, 1);
    }
    #[test]
    fn lodgers_do_not_have_a_claim() {
        let mut w = opening();
        let h = w.people[1].home;
        w.place(1, h);
        w.people[1].inventory[0] = 0;
        w.people[1].hunger = 100;
        let s = w.society.as_mut().unwrap();
        s.pantries[h] = 1;
        s.families[1] = House::Lodger;
        w.home_store(1);
        assert_eq!(w.people[1].inventory[0], 0);
        w.society.as_mut().unwrap().families[1] = House::Dependent(16);
        w.home_store(1);
        assert_eq!(w.people[1].inventory[0], 1);
        assert_eq!(w.society.unwrap().pantries[h], 0);
    }
    #[test]
    fn inputs_and_rights_are_checked() {
        let mut w = opening();
        assert!(w.plane_right(2));
        assert!(!w.plane_right(0));
        assert!(w.permission(0));
        assert!(w.plane_right(0));
        w.clock.now += 360;
        assert!(!w.plane_right(0));
        w.society.as_mut().unwrap().flour_waiting = 1;
        assert!(!w.inputs(0));
        assert_eq!(w.society.as_ref().unwrap().flour_waiting, 1);
        w.society.as_mut().unwrap().wood_waiting = 1;
        assert!(w.inputs(0));
        assert!(!w.inputs(0));
    }
    #[test]
    fn two_witnesses_one_order_and_replay() {
        let mut w = opening();
        w.society.as_mut().unwrap().reeve = Some(3);
        for i in 1..=5 {
            w.place(i, 10);
            w.people[i].activity = "visit".into();
            w.people[i].hunger = 20;
            w.people[i].fatigue = 20;
            w.people[i].traits[0] = 90;
        }
        w.people[1].coins = 10;
        let a = Account {
            incident: 101,
            at: w.clock.now - 200,
            source: 4,
            victim: 2,
            suspect: 1,
            act: "threat".into(),
            filed: true,
        };
        w.justice.as_mut().unwrap().docket.push_back(a.clone());
        w.hearing(1);
        assert_eq!(w.society.as_ref().unwrap().hearings, 0);
        w.justice
            .as_mut()
            .unwrap()
            .docket
            .push_back(Account { source: 5, ..a });
        w.hearing(1);
        assert_eq!(w.society.as_ref().unwrap().orders.len(), 1);
        let mut replay: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for state in [&mut w, &mut replay] {
            let before = state.people[2].coins;
            state.society.as_mut().unwrap().next_office = 0;
            state.hearing(1);
            state.hearing(1);
            assert_eq!(state.people[2].coins, before + 1);
            assert_eq!(state.people[1].coins, 9);
            state.advance(2 * DAY);
            state.check();
        }
        assert_eq!(w.hash(), replay.hash());
    }
    #[test]
    fn an_empty_fund_cannot_import() {
        let mut w = opening();
        w.place(3, 0);
        w.stock[0] = 0;
        let s = w.society.as_mut().unwrap();
        s.reeve = Some(3);
        w.people[3].inventory[0] = 0;
        w.relief(3);
        assert_eq!(w.society.as_ref().unwrap().imports, 0);
        w.society.as_mut().unwrap().fund = 3;
        w.relief(3);
        assert_eq!(w.society.as_ref().unwrap().imports, 2);
        assert_eq!(w.society.unwrap().fund, 0);
    }
    #[test]
    fn late_loan_survives_reload_and_is_paid_once() {
        // Zach wants a promise to survive the original exchange. Meeting again
        // lets the borrower settle it once, even after saving while overdue.
        let mut w = World::playable(53, 6);
        w.place(1, 1);
        w.place(2, 1);
        w.people[1].coins = 5;
        w.people[2].coins = 0;
        w.people[2].activity = "visit".into();
        w.people[1].tie(2).resentment = 0;
        assert!(w.offer_loan(1, 2, false));
        let id = w.society.as_ref().unwrap().debts[2].unwrap().claim.unwrap();
        w.place(2, 0);
        w.clock.now += DAY + 1;
        w.agreements(2);
        let mut w: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert!(w.ledger.claim(id).unwrap().overdue(w.clock.now));
        assert_eq!(w.society.as_ref().unwrap().late, 1);
        w.place(2, 1);
        w.people[2].hunger = 0;
        w.agreements(2);
        w.agreements(2);
        assert_eq!((w.people[1].coins, w.people[2].coins), (5, 0));
        assert!(w.ledger.claim(id).is_none());
        assert_eq!(w.society.as_ref().unwrap().returned, 1);
    }

    // Zach separates memory from truth. Another person's delivery is
    // invisible at the market and a purchased loaf must travel home.
    #[test]
    fn provisioning_uses_last_visit_and_requires_delivery() {
        let mut w = World::playable(53, 6);
        let h = w.member_home(2).unwrap();
        w.people[2].coins = 12;
        w.people[2].hunger = 0;
        w.people[2].inventory[0] = 0;
        w.clock.now = DAY;
        w.stock[0] = 100;
        w.place(2, 0);
        w.home_store(2);
        assert_eq!(w.people[2].inventory[0], 0);
        w.place(2, h);
        w.home_store(2);
        w.place(2, 0);
        w.society.as_mut().unwrap().pantries[h] = 1;
        w.home_store(2);
        assert_eq!(w.people[2].inventory[0], 1);
        assert_eq!(w.society.as_ref().unwrap().pantries[h], 1);
        w.place(2, h);
        w.home_store(2);
        assert_eq!(w.people[2].inventory[0], 0);
        assert_eq!(w.society.unwrap().pantries[h], 2);
    }
}
