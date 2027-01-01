//! A request carries a location and a witness's observation, never a suspect.
//! A trip can be wasted when someone else has already done the work.
use super::*;
use std::collections::BTreeMap;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Delegation {
    pub active: bool,
    pub appeals: Vec<Appeal>,
    pub returns: Vec<Visit>,
    pub ceremonies: BTreeMap<Id, Id>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Appeal {
    witness: Id,
    victim: Id,
    observed: u64,
    site: Id,
    next: u64,
    expires: u64,
    verified_until: u64,
    tried: Vec<Id>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Visit {
    pub(crate) carrier: Id,
    pub(crate) victim: Id,
    pub(crate) due: u64,
    pub(crate) event: u64,
}
impl World {
    pub(crate) fn ask_later(&mut self, i: Id, k: usize, observed: u64) {
        if i == 0
            || self.people[i].job == 8
            || self.people[i].job == 9
            || self.people[i].traits[2] + self.people[i].traits[5] >= 90
        {
            return;
        }
        let Some(d) = self
            .society
            .as_mut()
            .map(|s| &mut s.care.delegation)
            .filter(|d| d.active)
        else {
            return;
        };
        let t = self.clock.now;
        let b = &self.bodies[k];
        if !d
            .appeals
            .iter()
            .any(|a| a.witness == i && a.victim == b.victim)
        {
            d.appeals.push(Appeal {
                witness: i,
                victim: b.victim,
                site: b.site,
                observed,
                next: t + 240,
                verified_until: 0,
                expires: t + 2 * DAY,
                tried: vec![],
            });
        }
    }
    // A first sighting is insufficient to dispatch somebody hours later.
    // Visit the remembered location first. The site is checked only on arrival.
    pub(crate) fn recheck(&mut self, i: Id) -> bool {
        let t = self.clock.now;
        let c = &self.society.as_ref().unwrap().care;
        let Some(k) = c
            .delegation
            .appeals
            .iter()
            .position(|a| a.witness == i && t >= a.next)
        else {
            return false;
        };
        let a = &c.delegation.appeals[k];
        let (v, site, e) = (a.victim, a.site, a.observed);
        if t >= a.expires || c.checked.contains(&(i, v)) {
            self.society
                .as_mut()
                .unwrap()
                .care
                .delegation
                .appeals
                .remove(k);
            return false;
        }
        if t < a.verified_until {
            return false;
        }
        if self.people[i].site != site {
            self.record(i, Some(v), "went to check the scene", &[e]);
            self.care_trip(i, site);
            return true;
        }
        let visible = self.sight_line(i, v)
            && self
                .bodies
                .iter()
                .any(|b| b.victim == v && !b.cleared && !b.hidden && b.site == site);
        if !visible {
            self.society
                .as_mut()
                .unwrap()
                .care
                .delegation
                .appeals
                .remove(k);
            self.record(i, Some(v), "found no body to collect", &[e]);
            return false;
        }
        let proof = self.record(i, Some(v), "confirmed help still needed", &[e]);
        let a = &mut self.society.as_mut().unwrap().care.delegation.appeals[k];
        a.verified_until = t + 120;
        a.observed = proof;
        false
    }
    pub(crate) fn recruit(&mut self, i: Id) {
        let t = self.clock.now;
        let c = &self.society.as_ref().unwrap().care;
        let Some(k) = c
            .delegation
            .appeals
            .iter()
            .position(|a| a.witness == i && t >= a.next)
        else {
            return;
        };
        let a = &c.delegation.appeals[k];
        if t >= a.verified_until {
            return;
        }
        let v = a.victim;
        let site = a.site;
        let observed = a.observed;
        let p = &self.people[i];
        let absent = p.site == site
            && self.sight_line(i, v)
            && self.bodies.iter().any(|b| b.victim == v && b.cleared);
        if absent || t >= a.expires || c.checked.contains(&(i, v)) {
            self.society
                .as_mut()
                .unwrap()
                .care
                .delegation
                .appeals
                .remove(k);
            return;
        }
        let suspect = p
            .beliefs
            .iter()
            .rev()
            .find(|m| m.victim == v)
            .and_then(|m| m.suspect);
        let Some(j) = self.present[p.site]
            .iter()
            .copied()
            .filter(|&j| {
                j != 0
                    && j != i
                    && Some(j) != suspect
                    && !a.tried.contains(&j)
                    && self.local(i, j)
                    && self.people[j].activity != "sleep"
                    && p.trust(j) >= 30
            })
            .max_by_key(|&j| (matches!(self.people[j].job, 8 | 9), p.trust(j)))
        else {
            return;
        };
        // An existing undertaking can be communicated in person. Never consult
        // the remote status of the deceased to decide whether to ask.
        if let Some(&(who, cause)) = c
            .duty
            .get(&j)
            .or_else(|| c.transit.get(&j))
            .filter(|(who, _)| *who == v)
        {
            self.record(j, Some(i), "confirmed existing duty", &[observed, cause]);
            let s = self.society.as_mut().unwrap();
            s.care.delegation.appeals.remove(k);
            s.notes[i] = format!(
                "{} is already looking after {}.",
                self.people[j].name, self.people[who].name
            );
            return;
        }
        let q = &self.people[j];
        let refusal = if self.personal_danger(j) {
            Some("still in danger or shock")
        } else if q.age < 18 {
            Some("too young")
        } else if q.hunger >= 100 {
            Some("too hungry")
        } else if q.fatigue >= 120 {
            Some("too tired")
        } else if q.trust(i) < 25 || self.avoid(j, i).is_some() {
            Some("distrusts the requester")
        } else if c.duty.contains_key(&j) || c.transit.contains_key(&j) {
            Some("already committed")
        } else if c.checked.contains(&(j, v)) {
            Some("already investigated")
        } else if !matches!(q.job, 8 | 9) && q.traits[2] + q.traits[5] + q.trust(i) < 125 {
            Some("empathy plus loyalty and trust below 125")
        } else {
            None
        };
        let accepts = refusal.is_none();
        let ask = self.record(i, Some(j), "asked for help collecting a body", &[observed]);
        let answer = self.record(
            j,
            Some(v),
            if accepts {
                "accepted collection"
            } else {
                "declined collection"
            },
            &[ask],
        );
        self.events.back_mut().unwrap().blocked = refusal.map(String::from);
        let s = self.society.as_mut().unwrap();
        if accepts {
            s.care.delegation.appeals.remove(k);
            s.care.checked.insert((j, v));
            s.care.duty.insert(j, (v, answer));
            s.notes[i] = format!(
                "{} agreed to look for {} at the {}.",
                self.people[j].name, self.people[v].name, self.places[site]
            );
        } else {
            let a = &mut s.care.delegation.appeals[k];
            a.tried.push(j);
            a.next = t + 30;
        }
    }
    // Bind a timed service to one person. A second officiant cannot finish
    // someone else's service when the first body disappears from the queue.
    pub(crate) fn chapel(&mut self, i: Id) -> bool {
        let p = &self.people[i];
        let site = p.site;
        let t = self.clock.now;
        let c = &mut self.society.as_mut().unwrap().care;
        if let Some(v) = c.delegation.ceremonies.remove(&i) {
            if site == 8
                && matches!(p.activity.as_str(), "conducting burial" | "lay burial")
                && c.removed.contains_key(&v)
                && c.buried.insert(v)
            {
                c.delegation
                    .returns
                    .retain(|r| r.carrier != i || r.victim != v);
                let event = c.removed[&v];
                self.society.as_mut().unwrap().burials += 1;
                self.record(i, Some(v), "burial", &[event]);
                return false;
            }
        }
        if p.hunger >= 105 || p.fatigue >= 120 || self.personal_danger(i) {
            return false;
        }
        if site == 8 {
            let c = &mut self.society.as_mut().unwrap().care;
            c.delegation
                .returns
                .retain(|r| r.carrier != i || r.due <= t || !c.buried.contains(&r.victim));
        }
        let c = &self.society.as_ref().unwrap().care;
        let visit = c
            .delegation
            .returns
            .iter()
            .position(|r| r.carrier == i && t >= r.due);
        if site != 8 {
            if let Some(k) = visit {
                let r = &c.delegation.returns[k];
                self.record(i, Some(r.victim), "returning to check chapel", &[r.event]);
                self.care_trip(i, 8);
                return true;
            }
            return false;
        }
        // Anyone arriving back early can also see that their own task is done.
        let mut lay = None;
        if let Some(k) = visit {
            let c = &mut self.society.as_mut().unwrap().care;
            let r = c.delegation.returns.remove(k);
            if !c.buried.contains(&r.victim) {
                lay = Some(r.victim);
                // Keep the check pending if a service is interrupted.
                c.delegation.returns.push(Visit { due: t + 180, ..r });
            } else {
                self.record(i, Some(r.victim), "confirmed burial", &[r.event]);
            }
        }
        let c = &self.society.as_ref().unwrap().care;
        let priest = self.people[i].job == 8;
        let next = c.removed.iter().find(|(v, _)| {
            (priest || Some(**v) == lay)
                && !c.buried.contains(*v)
                && !c.delegation.ceremonies.iter().any(|(&j, u)| {
                    u == *v
                        && self.people[j].health > 0
                        && self.people[j].site == 8
                        && matches!(
                            self.people[j].activity.as_str(),
                            "conducting burial" | "lay burial"
                        )
                })
        });
        if let Some((&v, &e)) = next {
            self.society
                .as_mut()
                .unwrap()
                .care
                .delegation
                .ceremonies
                .insert(i, v);
            self.record(
                i,
                Some(v),
                if priest {
                    "began priestly burial"
                } else {
                    "began lay burial"
                },
                &[e],
            );
            self.schedule_task(
                i,
                if priest {
                    "conducting burial"
                } else {
                    "lay burial"
                },
                if priest { 60 } else { 90 },
            );
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn start(seed: u64) -> World {
        let mut w = World::archived_opening(seed, true);
        w.advance(0);
        w.inhabit("aftermath");
        assert!(w.damage(Some(0), 1, 100));
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w
    }
    #[test]
    fn stale_observation_does_not_dispatch_a_helper() {
        let mut w = start(25);
        w.advance(500);
        w.check();
        assert!(
            w.events
                .iter()
                .any(|e| e.kind == "found no body to collect")
        );
        assert!(
            !w.events
                .iter()
                .any(|e| e.kind == "asked for help collecting a body")
        );
    }
    #[test]
    fn no_remote_request_or_suspect_transfer() {
        let mut w = start(34);
        w.advance(244);
        let witness = 2;
        w.place(witness, 11);
        for j in w.present[11].clone() {
            if j != witness {
                w.place(j, 0)
            }
        }
        assert!(
            w.events
                .iter()
                .any(|e| e.kind == "confirmed help still needed")
        );
        let before = w.serial;
        w.recruit(witness);
        assert_eq!(before, w.serial);
        w.place(18, 11);
        w.people[18].activity = "visit".into();
        w.people[witness].tie(18).trust = 80;
        let old = w.people[18].beliefs.len();
        w.recruit(witness);
        assert_eq!(w.serial, before + 2);
        assert_eq!(old, w.people[18].beliefs.len());
    }
    #[test]
    fn declined_request_and_parallel_helpers_are_replayable() {
        let mut w = start(68);
        w.advance(390);
        w.check();
        assert!(
            w.events
                .iter()
                .any(|e| e.kind == "declined collection" && e.blocked.is_some())
        );
        assert_eq!(
            w.society
                .as_ref()
                .unwrap()
                .care
                .duty
                .values()
                .filter(|d| d.0 == 1)
                .count(),
            2
        );
        let mut restored: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for a in [&mut w, &mut restored] {
            a.advance(230);
            a.check();
            for k in ["removed body", "delivered to chapel", "burial"] {
                assert_eq!(
                    a.events
                        .iter()
                        .filter(|e| e.target == Some(1) && e.kind == k)
                        .count(),
                    1
                );
            }
            assert!(a.events.iter().any(|e| e.kind == "could not find body"));
        }
        assert_eq!(
            serde_json::to_vec(&w).unwrap(),
            serde_json::to_vec(&restored).unwrap()
        );
    }
    #[test]
    fn lay_service_waits_for_a_local_check_and_takes_time() {
        let mut w = start(25);
        w.advance(520);
        assert!(w.society.as_ref().unwrap().care.buried.is_empty());
        w.advance(25);
        assert_eq!(w.people[2].activity, "lay burial");
        assert_eq!(w.people[2].site, 8);
        w.advance(86);
        assert!(w.society.as_ref().unwrap().care.buried.is_empty());
        w.advance(1);
        w.check();
        let c = &w.society.as_ref().unwrap().care;
        assert!(c.buried.contains(&1));
        assert!(c.delegation.returns.is_empty());
    }
    #[test]
    fn interrupted_service_cannot_complete_from_another_site() {
        let mut w = start(25);
        w.advance(545);
        w.place(2, 0);
        w.people[2].activity = "visit".into();
        assert!(!w.chapel(2));
        assert!(w.society.as_ref().unwrap().care.buried.is_empty());
    }
    #[test]
    fn volunteers_and_clergy_remain_independent() {
        let mut w = start(34);
        w.advance(540);
        w.check();
        let events = &w.events;
        let ask = events
            .iter()
            .find(|e| e.kind == "asked for help collecting a body")
            .unwrap();
        let yes = events
            .iter()
            .find(|e| e.kind == "accepted collection")
            .unwrap();
        assert_eq!(yes.parents, vec![ask.id]);
        assert_eq!(Some(yes.actor), ask.target);
        assert!(
            events
                .iter()
                .any(|e| e.kind == "burial" && e.actor != yes.actor)
        );
    }
}
