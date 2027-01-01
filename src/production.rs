//! Batch 1. Workshop capital and trades in the optional productive village.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct Resource {
    pub available: u32,
    pub capacity: u32,
    pub daily: u32,
    pub renewed: u64,
    pub taken: u64,
}
impl Resource {
    pub(crate) fn refresh(&mut self, days: u64) {
        let gain =
            (days.saturating_mul(self.daily as u64)).min((self.capacity - self.available) as u64);
        self.available += gain as u32;
        self.renewed += gain;
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub site: usize,
    pub materials: BTreeMap<String, u32>,
    pub resource: Option<String>,
    pub quantity: u32,
    #[serde(default)]
    pub reserve: BTreeMap<String, u32>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Worker {
    pub practice: [u32; 12],
    pub missed: u32,
    pub delays: u32,
    pub next_change: u64,
    pub invested: i64,
    pub retrained: u32,
    pub side_jobs: u32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct BenchTool {
    pub owner: Id,
    pub partner: Option<Id>,
    pub user: Option<Id>,
    pub remaining: u32,
}
impl BenchTool {
    fn permits(&self, i: Id) -> bool {
        self.owner == i || self.partner == Some(i)
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Production {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<Box<Skills>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub living: Option<Box<Livelihood>>,
    pub resources: BTreeMap<String, Resource>,
    pub recipes: BTreeMap<String, Recipe>,
    pub side: BTreeMap<String, Recipe>,
    pub crafts: BTreeMap<String, u64>,
    pub workers: Vec<Worker>,
    pub planes: Vec<BenchTool>,
    pub repairs: u64,
    pub pooled: u64,
    pub plane_shifts: u64,
    pub last_day: u64,
    pub consumed: [i64; 12],
    pub blocked: [u64; 12],
    pub investment: bool,
    pub switching: bool,
    pub shared: bool,
}
impl Production {
    pub fn new(w: &World) -> Self {
        let resources = serde_json::from_str(include_str!("../data/resources.json")).unwrap();
        let recipes = serde_json::from_str(include_str!("../data/recipes.json")).unwrap();
        let mut workers = vec![Worker::default(); w.people.len()];
        for (p, a) in w.people.iter().zip(&mut workers) {
            a.practice[p.job] = 12;
        }
        Self {
            living: None,
            skills: None,
            resources,
            recipes,
            side: BTreeMap::new(),
            crafts: BTreeMap::new(),
            workers,
            planes: vec![],
            repairs: 0,
            pooled: 0,
            plane_shifts: 0,
            last_day: w.clock.now / DAY,
            consumed: [0; 12],
            blocked: [0; 12],
            investment: true,
            switching: true,
            shared: true,
        }
    }
    pub(crate) fn ready(&self, r: &Recipe, stock: &[i64; 12], site: usize) -> bool {
        r.site == site
            && r.quantity > 0
            && r.materials.iter().all(|(name, n)| {
                GOODS.iter().position(|g| g == name).is_some_and(|g| {
                    stock[g] >= i64::from(*n) + i64::from(*r.reserve.get(name).unwrap_or(&0))
                })
            })
            && r.resource
                .as_ref()
                .is_none_or(|name| self.resources.get(name).is_some_and(|s| s.available > 0))
    }
    pub(crate) fn consume(&mut self, r: &Recipe, stock: &mut [i64; 12]) {
        for (name, n) in &r.materials {
            let g = GOODS.iter().position(|g| g == name).unwrap();
            stock[g] -= i64::from(*n);
            self.consumed[g] += i64::from(*n);
        }
        if let Some(name) = &r.resource {
            let s = self.resources.get_mut(name).unwrap();
            s.available -= 1;
            s.taken += 1;
        }
    }
}
impl World {
    pub fn productive(&mut self) {
        assert!(self.society.is_some() && self.production.is_none());
        self.production = Some(Box::new(Production::new(self)));
    }
    pub(crate) fn ready_recipe(&mut self, i: Id) -> bool {
        if self.people[i].job == 1 && !self.board_order() {
            return false;
        }
        if self.people[i].job == 1 && self.board_outbid() {
            self.bakery_mut().outbid += 1;
            return false;
        }
        let Some(c) = &mut self.production else {
            return true;
        };
        let day = self.clock.now / DAY;
        if day > c.last_day {
            for s in c.resources.values_mut() {
                s.refresh(day - c.last_day);
            }
            c.last_day = day;
        }
        let job = self.people[i].job;
        if let Some(r) = c.recipes.get(GOODS[job]) {
            if !c.ready(r, &self.stock, self.people[i].site) {
                c.blocked[job] += 1;
                return false;
            }
        }
        true
    }
    pub(crate) fn practice(&mut self, i: Id, job: usize, base: u64) -> u64 {
        let Some(c) = &mut self.production else {
            return base;
        };
        let mut amount = base;
        if let Some(r) = c.recipes.get(GOODS[job]).cloned() {
            c.consume(&r, &mut self.stock);
            amount = u64::from(r.quantity);
        }
        let a = &mut c.workers[i];
        a.delays = 0;
        let level = a.practice[job];
        a.practice[job] = level.saturating_add(1);
        if let Some(s) = &mut c.skills {
            let f = &mut s.students[i].craft[job];
            f.last = Some(self.clock.now);
            f.recent = a.practice[job];
        }
        if level < 12 {
            amount.saturating_sub(1).max(1)
        } else if level >= 100 && level % 4 == 0 {
            amount + 1
        } else {
            amount
        }
    }
    pub(crate) fn extra_plane(&mut self, i: Id) -> bool {
        if self.production.is_none() || !self.at_bench(i) {
            return false;
        }
        let c = self.production.as_mut().unwrap();
        if let Some(t) = c
            .planes
            .iter_mut()
            .find(|t| t.permits(i) && t.user.is_none() && t.remaining > 0)
        {
            t.user = Some(i);
            t.remaining -= 1;
            c.plane_shifts += 1;
            return true;
        }
        false
    }
    pub fn can_sponsor(&self, i: Id) -> bool {
        i > 0
            && i < self.people.len()
            && self.people[i].job == 1
            && self.people[0].coins >= 4
            && self.local(0, i)
            && self.at_bench(i)
            && !self.needs_cleaning(1)
            && self.work_block(i).is_none()
            && self.at_bench(0)
            && self.stock[7] > 0
            && self.stock[2] > 0
            && self
                .production
                .as_ref()
                .is_some_and(|c| !c.planes.iter().any(|t| t.permits(i)))
    }
    pub fn sponsor(&mut self, i: Id) -> bool {
        if !self.can_sponsor(i) {
            return false;
        }
        self.forge_plane(0, i, None);
        true
    }
    fn forge_plane(&mut self, payer: Id, owner: Id, partner: Option<Id>) {
        let c = self.production.as_mut().unwrap();
        for g in [2, 7] {
            self.stock[g] -= 1;
            c.consumed[g] += 1;
        }
        let fee = if partner.is_some() { 2 } else { 4 };
        self.people[payer].coins -= fee;
        c.workers[payer].invested += fee;
        if let Some(j) = partner {
            self.people[j].coins -= 2;
            c.workers[j].invested += 2;
            c.pooled += 1;
        }
        self.treasury += 4;
        c.planes.push(BenchTool {
            owner,
            partner,
            user: None,
            remaining: 24,
        });
        self.record(
            payer,
            partner.or(Some(owner)),
            if partner.is_some() {
                "commissioned shared plane"
            } else {
                "commissioned plane"
            },
            &[],
        );
    }
    fn invest(&mut self, i: Id) {
        if self.people[i].job != 1
            || !self.at_bench(i)
            || self.stock[2] < 1
            || self.stock[7] < 1
            || self.needs_cleaning(1)
        {
            return;
        }
        let c = self.production.as_ref().unwrap();
        if !c.investment {
            return;
        }
        let coins = self.people[i].coins;
        if let Some(k) = c.planes.iter().position(|t| t.permits(i)) {
            let t = &c.planes[k];
            if t.user.is_none() && t.remaining == 0 && coins >= 2 {
                let c = self.production.as_mut().unwrap();
                for g in [2, 7] {
                    self.stock[g] -= 1;
                    c.consumed[g] += 1;
                }
                self.people[i].coins -= 1;
                self.treasury += 1;
                c.workers[i].invested += 1;
                c.planes[k].remaining = 24;
                c.repairs += 1;
                self.record(i, None, "repaired plane", &[]);
            }
            return;
        }
        if c.workers[i].delays < 2 {
            return;
        }
        if coins >= 5 {
            self.forge_plane(i, i, None);
        } else if c.shared && coins >= 3 {
            let partner = self.present[1].iter().copied().find(|&j| {
                j != i
                    && j != 0
                    && self.local(i, j)
                    && self.at_bench(j)
                    && self.people[j].job == 1
                    && self.people[j].activity != "sleep"
                    && self.people[j].coins >= 3
                    && self.people[j].hunger < 90
                    && c.workers[j].delays >= 2
                    && !c.planes.iter().any(|t| t.permits(j))
                    && self.people[j]
                        .ties
                        .iter()
                        .any(|t| t.other == i && t.trust >= 40)
            });
            if let Some(j) = partner {
                self.forge_plane(i, i, Some(j));
            }
        }
    }
    pub(crate) fn adapt(&mut self, i: Id) {
        if self.production.is_none()
            || self.people[i].destination.is_some()
            || self.people[i].hunger >= 90
            || self.work_block(i).is_some()
            || self.society.as_ref().unwrap().training[i].is_some()
        {
            return;
        }
        self.invest(i);
        let c = self.production.as_ref().unwrap();
        let a = &c.workers[i];
        if !c.switching
            || a.delays < 6
            || a.next_change > self.clock.now
            || self.people[i].site != 0
            || c.planes.iter().any(|t| t.permits(i) && t.remaining > 0)
        {
            return;
        }
        let old = self.people[i].job;
        // At market, ask a local experienced worker. Rank by stock actually on sale here.
        let eligible = self.present[0].iter().copied().filter(|&j| {
            let p = &self.people[j];
            j != 0
                && j != i
                && p.job != old
                && matches!(p.job, 0 | 1 | 2 | 3 | 4 | 7)
                && self.local(i, j)
                && p.activity != "sleep"
                && c.workers[j].practice[p.job] >= 30
                && p.ties.iter().all(|t| t.other != i || t.trust >= 30)
        });
        let mentor = if c.living.as_ref().is_some_and(|b| b.careers) {
            let Some(choice) = eligible
                .filter_map(|j| self.consider(i, j))
                .max_by_key(|r| (r.change, std::cmp::Reverse(r.mentor)))
            else {
                return;
            };
            let j = choice.mentor;
            let took = choice.took;
            let name = &self.people[j].name;
            let note = format!(
                "{name}: {}. Stay {} vs train {} coins in two days. {}",
                JOBS[choice.trade],
                choice.stay,
                choice.change,
                if choice.urgent {
                    "Need supper first."
                } else if took {
                    "Accepted."
                } else {
                    "Stayed."
                }
            );
            let d = &mut self.book_mut().unwrap().diaries[i];
            d.note = note;
            if d.pending.is_none() {
                d.pending = Some((
                    choice.at + 2 * DAY,
                    d.paid,
                    if took {
                        choice.change
                    } else {
                        choice.stay - choice.bridge
                    },
                ));
            }
            d.last_choice = Some(choice);
            if took {
                d.started = None;
            }
            took.then_some(j)
        } else {
            eligible.min_by_key(|&j| (self.stock[self.people[j].job], j))
        };
        if let Some(j) = mentor {
            let job = self.people[j].job;
            let c = self.production.as_mut().unwrap();
            let a = &mut c.workers[i];
            a.delays = 0;
            a.next_change = self.clock.now + 7 * DAY;
            a.retrained += 1;
            self.stop_search(i, "Apprenticeship");
            self.people[i].job = job;
            self.people[i].employer = None;
            let s = self.society.as_mut().unwrap();
            s.training[i] = Some((job, self.clock.now + 360));
            s.trainees += 1;
            self.record(i, Some(j), "accepted local apprenticeship", &[]);
        }
    }
    pub(crate) fn alternative(&mut self, i: Id) -> bool {
        if self.production.is_none() {
            return false;
        }
        self.experience(i, None, 0);
        let dirty = self.needs_cleaning(self.people[i].site);
        let Some(c) = &mut self.production else {
            return false;
        };
        let p = &self.people[i];
        let job = p.job;
        if p.destination.is_some() || p.site != SITES[job] || self.treasury < 2 {
            return false;
        }
        let a = &mut c.workers[i];
        a.missed += 1;
        a.delays = a.delays.saturating_add(1);
        if a.delays < 2 || dirty {
            return false;
        }
        if let Some((name, r)) = c
            .side
            .iter()
            .find(|(_, r)| c.ready(r, &self.stock, p.site))
            .map(|(n, r)| (n.clone(), r.clone()))
        {
            c.consume(&r, &mut self.stock);
            *c.crafts.entry(name.clone()).or_default() += u64::from(r.quantity);
            c.workers[i].side_jobs += 1;
            self.treasury -= 1;
            self.people[i].coins += 1;
            self.people[i].activity = format!("making {name}");
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn workshop() -> World {
        let mut w = World::new(53, 50);
        w.inhabit("village");
        w.productive();
        for i in 0..=3 {
            w.place(i, 1);
            w.people[i].coins = 10;
            w.people[i].job = 1;
        }
        w
    }
    #[test]
    fn no_wood_no_wear_or_wage() {
        let mut w = workshop();
        assert!(w.sponsor(2));
        assert!(!w.sponsor(2));
        w.stock[7] = 0;
        let old = w.accounts();
        assert!(!w.work(2));
        assert_eq!(old, w.accounts());
        assert_eq!(w.production.unwrap().planes[0].remaining, 24);
    }
    #[test]
    fn partners_take_turns_and_repair() {
        let mut w = workshop();
        w.forge_plane(1, 1, Some(2));
        assert!(!w.extra_plane(3));
        for n in 0..24 {
            let i = n % 2 + 1;
            assert!(w.extra_plane(i));
            assert!(!w.extra_plane(3 - i));
            w.finish_plane(i);
        }
        assert!(!w.extra_plane(1));
        let cost = w.people[2].coins;
        w.invest(2);
        assert_eq!(w.people[2].coins, cost - 1);
        assert!(w.extra_plane(1));
        w.finish_plane(1);
        assert_eq!(w.production.unwrap().repairs, 1);
    }
    #[test]
    fn resources_regrow_without_exceeding_capacity() {
        let mut w = workshop();
        let c = w.production.as_mut().unwrap();
        let r = c.resources.get_mut("woodland").unwrap();
        r.available = 0;
        r.refresh(1);
        assert_eq!(r.available, 20);
        r.refresh(500);
        assert_eq!(r.available, 40);
        assert_eq!(r.renewed, 40);
    }
    #[test]
    fn side_trade_from_data_respects_inputs() {
        let mut w = workshop();
        let c = w.production.as_mut().unwrap();
        c.side =
            serde_json::from_str(r#"{"tiles":{"site":1,"materials":{"wood":2},"quantity":3}}"#)
                .unwrap();
        c.workers[1].delays = 2;
        w.stock[7] = 1;
        assert!(!w.alternative(1));
        w.stock[7] = 2;
        assert!(w.alternative(1));
        assert_eq!(w.stock[7], 0);
        assert_eq!(w.production.unwrap().crafts["tiles"], 3);
    }
    #[test]
    fn no_remote_apprenticeship() {
        let mut w = workshop();
        w.place(2, 0);
        for j in w.present[0].clone() {
            if j != 2 {
                w.place(j, 3);
            }
        }
        let c = w.production.as_mut().unwrap();
        c.workers[2].delays = 6;
        c.workers[3].practice[7] = 40;
        w.people[3].job = 7;
        w.people[3].activity = "visit".into();
        w.people[3].tie(2).trust = 70;
        w.adapt(2);
        assert_eq!(w.people[2].job, 1);
        w.place(3, 0);
        w.adapt(2);
        assert_eq!(w.people[2].job, 7);
        assert_eq!(w.society.unwrap().training[2], Some((7, 360)));
    }
    #[test]
    fn mid_shift_restart() {
        let mut w = World::archived_opening(53, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.productive();
        let until = w.clock.now + DAY * 7;
        while w.clock.now < until
            && !w
                .production
                .as_ref()
                .unwrap()
                .planes
                .iter()
                .any(|p| p.user.is_some())
        {
            w.step();
        }
        assert!(w.clock.now < until);
        let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        w.advance(2 * DAY);
        copy.advance(2 * DAY);
        copy.check();
        assert!(serde_json::to_vec(&copy).unwrap() == serde_json::to_vec(&w).unwrap());
    }
}
