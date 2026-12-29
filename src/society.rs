//! Additional rules enabled only for the living village and matched trials.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Society {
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
        self.society = Some(Society {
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
            failed_harvest: if shock == "winter" {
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

        self.home_store(i);

        self.agreements(i);

        if self.people[i].site == 0 {
            self.cart();
        }

        self.rebuild(i);

        self.office(i);

        self.hearing(i);

        self.relief(i);
    }
    pub fn exposure(&self, i: Id, j: Id) -> i32 {
        let Some(s) = &self.society else { return 0 };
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
        let p = &mut self.people[i];
        let h = p.home;
        let s = self.society.as_mut().unwrap();
        if p.site != h || s.families[i] == House::Lodger {
            return;
        }
        if p.inventory[0] == 0 && p.hunger >= 75 && s.pantries[h] > 0 {
            s.pantries[h] -= 1;
            p.inventory[0] += 1;
            s.shared += 1;
            s.notes[i] = "Took a household loaf".into();
            self.record(i, None, "pantry draw", &[]);
        } else if p.inventory[0] > 0
            && p.hunger < 45
            && p.traits[5] > 40
            && s.pantries[h] < 2
            && !matches!(s.families[i], House::Dependent(_))
        {
            p.inventory[0] -= 1;
            s.pantries[h] += 1;
            s.notes[i] = "Left bread at home".into();
            self.record(i, None, "pantry deposit", &[]);
        }
    }
    pub fn conversation(&self, i: Id) -> String {
        let s = self.society.as_ref().unwrap();
        let p = &self.people[i];
        let who = match s.families[i] {
            House::Head => "I keep this household".into(),
            House::Kin(h) => format!("I am kin to {}", self.people[h].name),
            House::Dependent(h) => format!("I depend on {}", self.people[h].name),
            House::Lodger => "I rent a room".into(),
        };
        format!("{who} at {}. {}", self.places[p.home], s.notes[i])
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Promise {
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
            self.people[l].inventory[9] -= 1;
            self.people[b].inventory[9] += 1;
        } else {
            if self.people[l].coins <= 0 || self.people[b].coins > 3 {
                return false;
            }
            self.people[l].coins -= 1;
            self.people[b].coins += 1;
        }
        s.issued += 1;
        s.debts[b] = Some(Promise {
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
                if d.tool {
                    self.people[i].inventory[9] -= 1;
                    self.people[l].inventory[9] += 1;
                } else {
                    self.people[i].coins -= 1;
                    self.people[l].coins += 1;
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
        s.permit = Some((o, i, self.clock.now + 360));
        self.record(o, Some(i), "plane permission", &[]);
        true
    }
}

impl World {
    fn cart(&mut self) {
        let s = self.society.as_mut().unwrap();
        if s.last_cart + 180 > self.clock.now {
            return;
        }
        s.last_cart = self.clock.now;
        for (g, store) in [(4, &mut s.flour_waiting), (7, &mut s.wood_waiting)] {
            let units = self.stock[g].min(10).min((32 - *store).max(0));
            self.stock[g] -= units;
            *store += units;
            s.delivered += units;
        }
        s.shipments += 1;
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
            }
            4 => {
                if self.clock.now < s.closed_until || self.stock[3] < 1 {
                    return false;
                }
                self.stock[3] -= 1;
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
        if s.last_cart + 180 > self.clock.now {
            return false;
        }
        let before = s.delivered;
        self.cart();
        if self.society.as_ref().unwrap().delivered == before {
            return false;
        }
        self.treasury -= 1;
        self.people[0].coins += 1;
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
            if t >= end && site == SITES[job] {
                self.society.as_mut().unwrap().training[i] = None;
                self.record(i, None, "training complete", &[]);
            }
            return;
        }
        if let Some(b) = self.bodies.iter().find(|b| {
            b.site == site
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
        if site == 0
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
        if self.people[i].job == 1
            && self.people[i].employer.is_none()
            && self.people[i].traits[6] >= 20
        {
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
            s.fund += 1;
            s.taxes += 1;
            self.people[i].coins -= 1;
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
            self.people[i].coins -= 1;
            self.people[v].coins += 1;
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
        p.inventory[0] -= 1;
        s.reserve += 1;
        s.donated += 1;
        self.record(i, None, "donated bread", &[]);
        true
    }
    fn relief(&mut self, i: Id) {
        if self.people[i].site != 0 {
            return;
        }
        let t = self.clock.now;
        let s = self.society.as_mut().unwrap();
        if s.policy == 0 {
            return;
        }
        let p = &mut self.people[i];
        if s.reserve > 0 && p.inventory[0] == 0 && p.hunger >= 110 && t >= s.next_help {
            s.reserve -= 1;
            p.inventory[0] += 1;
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
            s.fund -= price;
            s.paid += price;
            self.treasury += price;
            self.stock[0] -= 1;
            s.reserve += 1;
            s.bought += 1;
            s.next_office = t + 60;
            self.record(i, None, "stocked relief", &[]);
        } else {
            let s = self.society.as_mut().unwrap();
            if s.policy == 2 && s.fund >= 3 && self.stock[0] < 5 && s.shock != "famine" {
                s.fund -= 3;
                s.paid += 3;
                s.imports += 2;
                s.reserve += 2;
                s.next_office = t + 360;
                self.record(i, None, "imported bread", &[]);
            }
        }
    }
}
