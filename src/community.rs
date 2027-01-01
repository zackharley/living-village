//! New rules are opt-in so earlier studies still use their original transitions.
use super::*;
use std::collections::BTreeMap;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Care {
    #[serde(default)]
    pub delegation: crate::delegation::Delegation,
    pub active: bool,
    pub help: BTreeMap<Id, (Id, u64, u64)>,
    pub duty: BTreeMap<Id, (Id, u64)>,
    pub removed: BTreeMap<Id, u64>,
    pub dirty: BTreeSet<Id>,
    pub buried: BTreeSet<Id>,
    pub transit: BTreeMap<Id, (Id, u64)>,
    pub checked: BTreeSet<(Id, Id)>,
    pub rested: BTreeMap<Id, u64>,
    pub relief_due: u64,
    pub warned: BTreeSet<(Id, Id, u64)>,
}
impl World {
    pub fn living(&self) -> bool {
        self.society.as_ref().is_some_and(|s| s.care.active)
    }
    pub fn inhabit(&mut self, case: &str) {
        self.inhabit_m60(case);
        self.society.as_mut().unwrap().care.delegation.active = true;
    }
    pub fn inhabit_m60(&mut self, case: &str) {
        self.settle(case);
        let s = self.society.as_mut().unwrap();
        s.care.active = true;
        // Use the same people and homes as the historical experiments.
        let mut homes: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        for (i, p) in self.people.iter().enumerate().skip(1) {
            homes.entry(p.home).or_default().push(i);
        }
        for members in homes.values() {
            let h = *members
                .iter()
                .max_by_key(|&&i| {
                    let p = &self.people[i];
                    (p.age >= 21, p.age < 65, p.coins, p.age)
                })
                .unwrap();
            for &i in members {
                let p = &self.people[i];
                s.families[i] = if i == h {
                    House::Head
                } else if p.age < 21 && p.coins < 3 {
                    House::Dependent(h)
                } else if draw(self.seed, 0, i, 912) % 3 == 0 {
                    House::Lodger
                } else {
                    House::Kin(h)
                };
                if i != h && s.families[i] != House::Lodger {
                    for (a, b) in [(i, h), (h, i)] {
                        let link = self.people[a].tie(b);
                        link.obligation = link.obligation.max(35);
                        link.trust = link.trust.max(45);
                    }
                }
            }
        }
    }
    pub(crate) fn successor(&self, v: Id) -> Option<Id> {
        let p = &self.people[v];
        let candidates = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, q)| q.home == p.home && q.health > 0);
        if !self.living() {
            return candidates.map(|(i, _)| i).next();
        }
        let s = self.society.as_ref()?;
        candidates
            .filter(|(i, _)| *i != 0)
            .max_by_key(|(i, q)| {
                let family = |j| s.families[j] != House::Lodger;
                (
                    family(v) && family(*i),
                    q.age >= 18,
                    q.job == p.job,
                    p.trust(*i),
                    q.age,
                    draw(self.seed, 0, *i, 901),
                )
            })
            .map(|(i, _)| i)
    }
    // Revisit shock at short intervals and when someone comes within sight.
    pub(crate) fn notice_arrival(&mut self, i: Id) {
        if !self.living() {
            return;
        }
        for j in self.present[self.people[i].site].clone() {
            if j != 0
                && i != j
                && self.people[j].activity == "regroup"
                && self.local(i, j)
                && self
                    .clock
                    .entries
                    .iter()
                    .any(|&(t, _, k)| k == j && t > self.clock.now + 1)
            {
                self.clock.cancel(j);
                self.clock.add(self.clock.now + 1, j);
            }
        }
    }
    pub(crate) fn reconsider(&mut self, i: Id, end: u64) -> bool {
        let t = self.clock.now;
        let p = &self.people[i];
        let state = &self.situations[&i];
        let suspect = p
            .beliefs
            .iter()
            .rev()
            .find(|m| m.via == "sight")
            .and_then(|m| m.suspect);
        let danger = suspect.is_some_and(|j| self.local(i, j))
            || state.threat.is_some_and(|(j, e)| t < e && self.local(i, j));
        let friend = self.present[p.site]
            .iter()
            .copied()
            .filter(|&j| {
                j != 0
                    && j != i
                    && Some(j) != suspect
                    && self.local(i, j)
                    && self.people[j].activity != "sleep"
                    && p.ties.iter().any(|a| a.other == j && a.trust >= 35)
            })
            .max_by_key(|&j| p.trust(j));
        let exit = p.home;
        let mut leave = danger;
        if let Some(j) = friend.filter(|_| !danger) {
            let trusted = p.trust(j) >= 60 || p.home == self.people[j].home;
            let incident = state.memories.back().map_or(0, |m| m.incident);
            if incident != 0
                && self
                    .society
                    .as_mut()
                    .unwrap()
                    .care
                    .warned
                    .insert((i, j, incident))
            {
                let cause = self.people[i].last;
                if self.tell(i, j, None) {
                    self.record(i, Some(j), "warned a neighbour", &[cause]);
                    self.society.as_mut().unwrap().notes[i] =
                        format!("I warned {} about what I saw.", self.people[j].name);
                }
            }
            leave = trusted;
        }
        if leave && exit != self.people[i].site {
            self.record(
                i,
                if danger { suspect } else { friend },
                if danger {
                    "sought shelter from danger"
                } else {
                    "left after seeing someone trusted"
                },
                &[self.people[i].last],
            );
            self.situations.get_mut(&i).unwrap().escape = true;
            let d = self.travel(i, exit);
            self.clock.add(t + d, i);
        } else {
            self.people[i].activity = "regroup".into();
            self.clock.add(end.min(t + 10), i);
        }
        true
    }
    pub(crate) fn remember_request(&mut self, i: Id, j: Id, e: u64) {
        if !self.living() || j == 0 || !self.local(i, j) {
            return;
        }
        let p = &self.people[j];
        if p.activity != "sleep" && p.trust(i) + p.traits[2] >= 95 {
            self.society
                .as_mut()
                .unwrap()
                .care
                .help
                .entry(j)
                .or_insert((i, self.clock.now + 2 * DAY, e));
        }
    }
    pub(crate) fn follow_up(&mut self, i: Id) {
        let t = self.clock.now;
        let Some(&(j, end, e)) = self.society.as_ref().unwrap().care.help.get(&i) else {
            return;
        };
        if end <= t {
            self.society.as_mut().unwrap().care.help.remove(&i);
            return;
        }
        let p = &self.people[i];
        if p.hunger >= 75 {
            return;
        }
        if p.site == 0 && p.inventory[0] == 0 && p.coins >= 3 * self.price(0) && self.buy(i, 0) {
            self.record(i, Some(j), "bought bread after a request", &[e]);
        }
        if self.local(i, j) && self.share(i, j) {
            self.record(i, Some(j), "answered an earlier request", &[e]);
            self.society.as_mut().unwrap().care.help.remove(&i);
        }
    }
    pub(crate) fn hiring(&self, i: Id) -> bool {
        let p = &self.people[i];
        if !self.living() {
            return p.traits[6] >= 20;
        }
        let owner = self.plane.owner;
        let q = &self.people[owner];
        let pressure = if p.coins == 0 && p.hunger >= 80 {
            35
        } else {
            0
        };
        q.job == 1
            && q.age >= 18
            && q.site == 1
            && q.coins >= 1
            && p.traits[6] + pressure >= 20
            && self
                .people
                .iter()
                .filter(|x| x.health > 0 && x.employer == Some(owner))
                .count()
                < 2
    }
}
impl World {
    pub fn needs_cleaning(&self, site: Id) -> bool {
        self.society
            .as_ref()
            .is_some_and(|s| s.care.dirty.contains(&site))
    }
    pub(crate) fn care_trip(&mut self, i: Id, site: Id) {
        self.finish_plane(i);
        let d = self.travel(i, site);
        self.clock.add(self.clock.now + d, i);
    }
    pub(crate) fn aftercare(&mut self, i: Id) -> bool {
        if !self.living() {
            return false;
        }
        let t = self.clock.now;
        let p = &self.people[i];
        let site = p.site;
        let s = &mut self.society.as_mut().unwrap().care;
        if p.activity == "sleep"
            && p.hunger < 75
            && p.health < 100
            && s.rested.get(&i).is_none_or(|u| t >= u + DAY)
        {
            s.rested.insert(i, t);
            let q = &mut self.people[i];
            q.health = (q.health + 5).min(100);
            q.injuries = (q.injuries - 5).max(0);
            self.record(i, None, "recovered after rest", &[]);
        }
        if self.bodies.is_empty() {
            return false;
        }
        let p = &self.people[i];
        let s = &self.society.as_ref().unwrap().care;
        if p.activity == "cleaning" && s.dirty.contains(&site) {
            self.society.as_mut().unwrap().care.dirty.remove(&site);
            self.record(i, None, "finished cleaning", &[]);
            return false;
        }
        if s.delegation.active {
            if self.chapel(i) {
                return true;
            }
        } else if site == 8 && p.job == 8 {
            if let Some((&v, &e)) = s.removed.iter().find(|(v, _)| !s.buried.contains(*v)) {
                if p.activity == "conducting burial" {
                    let a = self.society.as_mut().unwrap();
                    a.care.buried.insert(v);
                    a.burials += 1;
                    self.record(i, Some(v), "burial", &[e]);
                } else if p.hunger < 100 {
                    self.schedule_task(i, "conducting burial", 60);
                    return true;
                }
            }
        }
        let p = &self.people[i];
        if p.hunger >= 105
            || p.fatigue >= 120
            || self.situations.get(&i).is_some_and(|s| s.shock_until > t)
        {
            return false;
        }
        if self.society.as_ref().unwrap().care.delegation.active {
            if self.personal_danger(i) {
                return false;
            }
            if self.recheck(i) {
                return true;
            }
            self.recruit(i);
        }
        let p = &self.people[i];
        if self.needs_cleaning(site) && SITES[p.job] == site && self.work_block(i).is_none() {
            self.finish_plane(i);
            self.schedule_task(i, "cleaning", 45);
            return true;
        }
        let care = &self.society.as_ref().unwrap().care;
        if let Some(&(v, e)) = care.duty.get(&i) {
            let b = self.bodies.iter().find(|b| b.victim == v).unwrap();
            if b.site != site {
                self.care_trip(i, b.site);
                return true;
            }
            if b.cleared || b.hidden || !self.sight_line(i, v) {
                self.society.as_mut().unwrap().care.duty.remove(&i);
                self.record(i, Some(v), "could not find body", &[e]);
                return false;
            }
            if self
                .work_block(i)
                .is_some_and(|why| why.contains("attacker") || why.contains("threatened"))
            {
                return false;
            }
            if p.activity != "preparing removal" {
                self.finish_plane(i);
                self.schedule_task(i, "preparing removal", 30);
                return true;
            }
            let bloody = b.blood;
            let b = self.bodies.iter_mut().find(|b| b.victim == v).unwrap();
            b.cleared = true;
            b.blood = false;
            let event = self.record(i, Some(v), "removed body", &[e]);
            self.settle_estate(v, event);
            let care = &mut self.society.as_mut().unwrap().care;
            care.duty.remove(&i);
            if bloody {
                care.dirty.insert(site);
            }
            care.transit.insert(i, (v, event));
            self.care_trip(i, 8);
            return true;
        }
        if let Some(m) = self.situations.get(&i).and_then(|state| {
            state
                .memories
                .iter()
                .rev()
                .find(|m| t < m.avoid_until + DAY)
        }) {
            let willing = p.job == 9 || p.job == 8 || p.traits[2] + p.traits[5] >= 90;
            if let Some(b) = self.bodies.iter().find(|b| {
                willing && b.cause == m.incident && !care.checked.contains(&(i, b.victim))
            }) {
                let v = b.victim;
                let e = self.record(i, Some(v), "undertook to collect body", &[m.observed]);
                let c = &mut self.society.as_mut().unwrap().care;
                c.checked.insert((i, v));
                c.duty.insert(i, (v, e));
                self.finish_plane(i);
                self.schedule_task(i, "arranging removal", 10);
                return true;
            }
        }
        false
    }
    pub(crate) fn deliver(&mut self, i: Id) -> bool {
        let Some(&(v, e)) = self.society.as_ref().and_then(|s| s.care.transit.get(&i)) else {
            return false;
        };
        if self.people[i].site != 8 {
            self.care_trip(i, 8);
            return true;
        }
        let event = self.record(i, Some(v), "delivered to chapel", &[e]);
        let c = &mut self.society.as_mut().unwrap().care;
        c.transit.remove(&i);
        c.removed.insert(v, event);
        if c.delegation.active {
            c.delegation.returns.push(crate::delegation::Visit {
                carrier: i,
                victim: v,
                due: self.clock.now + 360,
                event,
            });
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn beginning(seed: u64, blood: Option<bool>) -> World {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        w.inhabit(if blood.is_some() {
            "aftermath"
        } else {
            "village"
        });
        if let Some(b) = blood {
            assert!(w.damage_with_evidence(Some(0), 1, 100, b));
            w.advance(0);
        }
        w.begin_survival("ordinary");
        w.enable_justice();
        w
    }
    #[test]
    fn no_estate_before_removal_and_replay_mid_task() {
        let mut w = beginning(44, Some(true));
        let before = w.output[1];
        w.advance(190);
        w.check();
        assert_eq!(w.plane.owner, 1);
        assert!(w.bodies[0].heir.is_none());
        assert!(!w.society.as_ref().unwrap().care.duty.is_empty());
        let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for state in [&mut w, &mut copy] {
            state.advance(30);
            state.check();
            assert!(state.bodies[0].cleared && state.needs_cleaning(1));
            assert_eq!(state.output[1], before);
            assert_eq!(state.bodies[0].heir, Some(state.plane.owner));
            assert!(state.society.as_ref().unwrap().care.buried.is_empty());
            state.advance(3 * DAY);
            state.check();
            assert!(!state.needs_cleaning(1));
            assert!(state.output[1] > before);
            assert_eq!(state.society.as_ref().unwrap().burials, 1);
        }
        assert_eq!(
            serde_json::to_vec(&w).unwrap(),
            serde_json::to_vec(&copy).unwrap()
        );
    }
    #[test]
    fn trust_can_interrupt_regroup() {
        let mut w = beginning(44, Some(true));
        w.advance(60);
        assert_eq!(w.people[2].activity, "regroup");
        w.advance(3);
        w.check();
        assert_eq!(w.people[2].destination, Some(w.people[2].home));
        assert!(
            w.events
                .iter()
                .any(|e| e.actor == 2 && e.target == Some(32) && e.kind == "warned a neighbour")
        );
        assert!(w.work_block(2).is_some());
    }
    #[test]
    fn no_blood_preserves_eyewitness() {
        let mut w = beginning(44, Some(false));
        assert!(
            w.people[2]
                .beliefs
                .iter()
                .any(|m| m.via == "sight" && m.suspect == Some(0))
        );
        w.advance(220);
        assert!(w.bodies[0].cleared);
        assert!(!w.needs_cleaning(1));
        w.check();
    }
    #[test]
    fn hunger_changes_eligibility_but_does_not_create_a_job() {
        let mut w = beginning(53, None);
        w.place(8, 1);
        w.people[8].coins = 0;
        w.people[8].hunger = 50;
        assert!(!w.hiring(8));
        w.people[8].hunger = 100;
        assert!(w.hiring(8));
        w.people[5].employer = Some(1);
        assert!(!w.hiring(8));
    }
    #[test]
    fn no_remote_help_or_unlimited_promises() {
        let mut w = beginning(53, None);
        w.people[5].traits[2] = 100;
        w.place(5, 1);
        w.place(8, 0);
        w.remember_request(8, 5, 1);
        assert!(w.society.as_ref().unwrap().care.help.is_empty());
        w.place(8, 1);
        w.remember_request(8, 5, 1);
        w.remember_request(8, 5, 2);
        assert_eq!(w.society.as_ref().unwrap().care.help[&5].2, 1);
        w.clock.now += 2 * DAY;
        w.follow_up(5);
        assert!(w.society.as_ref().unwrap().care.help.is_empty());
    }
    #[test]
    fn one_head_per_home() {
        let w = beginning(53, None);
        let s = w.society.as_ref().unwrap();
        for p in &w.people[1..] {
            assert_eq!(
                w.people
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|(j, q)| p.home == q.home && s.families[*j] == House::Head)
                    .count(),
                1
            );
        }
    }
}
