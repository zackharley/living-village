//! Only local perception creates a place association. Rumours alone never do.
use super::*;

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Situation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise: Option<(u64, u64)>,
    pub memories: VecDeque<Imprint>,
    pub interrupted: Option<String>,
    pub listener: Option<Id>,
    pub pending: Option<u64>,
    pub threat: Option<(Id, u64)>,
    pub escape: bool,
    pub shock_until: u64,
    pub response: Option<Response>,
    pub work_reason: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Imprint {
    pub site: Id,
    pub incident: u64,
    pub observed: u64,
    pub avoid_until: u64,
    pub bloody: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Response {
    pub at: u64,
    pub choice: String,
    pub danger: i32,
    pub suspect_present: bool,
    pub threatened: bool,
    pub allies: i32,
    pub escape_minutes: u64,
    pub candidates: [i32; 4],
    pub interrupted: String,
    pub reason: String,
}

pub const RESPONSES: [&str; 4] = ["flee", "freeze", "call for help", "report immediately"];

impl World {
    // Called on direct perception or after detection of a concealed body.
    pub(crate) fn imprint(&mut self, i: Id, k: usize, observed: u64) {
        let modern = self.living();
        let body = &self.bodies[k];
        let state = self.situations.entry(i).or_default();
        if state.memories.iter().any(|m| m.incident == body.cause) {
            return;
        }
        self.ask_later(i, k, observed);
        let body = &self.bodies[k];
        let p = &self.people[i];
        let state = self.situations.get_mut(&i).unwrap();
        let intensity = (p.emotions[0] + p.emotions[2] + 100 - p.traits[1]).max(0) as u64;
        let duration = 180
            + intensity * 18
            + if modern {
                if body.blood { 180 } else { 0 }
            } else if body.blood {
                DAY
            } else {
                0
            };
        if state.memories.len() == 16 {
            state.memories.pop_front();
        }
        state.memories.push_back(Imprint {
            site: p.site,
            incident: body.cause,
            observed,
            avoid_until: self.clock.now + duration,
            bloody: body.blood,
        });
        if i != 0 && state.pending.is_none() {
            state.pending = Some(observed)
        }
    }

    pub(crate) fn interrupt(&mut self, i: Id, cause: u64) {
        self.stop_search(i, "Danger interrupted the search.");
        self.drop_plane(i, cause);
        if i == 0 {
            return;
        }
        let state = self.situations.entry(i).or_default();
        state.pending = Some(cause);
        if state.interrupted.is_none() {
            state.interrupted = Some(std::mem::replace(
                &mut self.people[i].activity,
                "interrupted".into(),
            ));
        }
        self.clock.cancel(i);
        self.clock.add(self.clock.now, i);
    }

    pub fn threaten(&mut self, i: Id, j: Id) -> bool {
        if i == j || !self.local(i, j) {
            return false;
        }
        let e = self.record(i, Some(j), "threat", &[]);
        self.people[j].emotions[0] = self.people[j].emotions[0].max(85);
        self.people[j].tie(i).trust = 0;
        self.situations.entry(j).or_default().threat = Some((i, self.clock.now + DAY));
        self.interrupt(j, e);
        true
    }

    pub fn clear_scene(&mut self, v: Id) -> bool {
        let Some(b) = self.bodies.iter_mut().find(|b| b.victim == v && !b.cleared) else {
            return false;
        };
        b.cleared = true;
        b.blood = false;
        let e = b.cause;
        if let Some(s) = &mut self.society {
            s.burials += 1;
        }
        self.record(v, None, "scene cleared", &[e]);
        true
    }

    pub fn work_block(&self, i: Id) -> Option<&'static str> {
        let p = &self.people[i];
        let state = self.situations.get(&i)?;
        if state.pending.is_some() {
            return Some("An immediate danger needs attention");
        }
        if self.clock.now < state.shock_until {
            return Some("Still in shock");
        }
        if state
            .threat
            .is_some_and(|(j, end)| end > self.clock.now && self.local(i, j))
        {
            return Some("The person who threatened me is here");
        }
        let work = SITES[p.job];
        // Check recognition at the destination. No remote tracking of a suspect.
        if p.site == work
            && p.beliefs.iter().any(|m| {
                m.via == "sight"
                    && m.confidence >= 80
                    && m.suspect.is_some_and(|j| j != i && self.local(i, j))
                    && self.clock.now - m.at < 7 * DAY
            })
        {
            return Some("I recognise a recent attacker at the workplace");
        }
        for m in state.memories.iter().rev().filter(|m| m.site == work) {
            // Only inspect a physical obstruction at the actual work site.
            if p.site == work
                && p.destination.is_none()
                && self.bodies.iter().any(|b| {
                    b.cause == m.incident && !b.cleared && (!b.hidden || b.found_at.is_some())
                })
            {
                if m.bloody {
                    return Some("Blood and a body obstruct the work area");
                }
                if p.job != 8 {
                    return Some("A body occupies the work area");
                }
            }
            if m.avoid_until > self.clock.now {
                return Some("The memory of a death makes this workplace distressing");
            }
        }
        None
    }

    pub(crate) fn react(&mut self, i: Id) -> bool {
        let Some(cause) = self.situations.get_mut(&i).and_then(|s| s.pending.take()) else {
            return false;
        };
        let t = self.clock.now;
        let state = &self.situations[&i];
        let p = &self.people[i];
        let site = p.site;
        let memory = p
            .beliefs
            .iter()
            .rev()
            .find(|m| m.at == t && matches!(m.via.as_str(), "body" | "sound" | "sight"));
        let suspect = memory.and_then(|m| m.suspect).filter(|&j| j != i);
        let nearby = suspect.is_some_and(|j| self.local(i, j));
        let threat = state.threat.filter(|&(j, end)| end > t && self.local(i, j));
        let allies = self.present[site]
            .iter()
            .filter(|&&j| {
                j != i
                    && Some(j) != suspect
                    && Some(j) != threat.map(|x| x.0)
                    && self.local(i, j)
                    && p.trust(j) >= 35
            })
            .take(3)
            .count() as i32;
        let blood = state
            .memories
            .back()
            .is_some_and(|m| m.site == site && m.bloody);
        let [
            honesty,
            courage,
            empathy,
            _,
            _,
            loyalty,
            _,
            _,
            risk,
            social,
            _,
        ] = p.traits;
        let fear = p.emotions[0];
        let danger = (fear / 2
            + 20 * i32::from(blood)
            + 65 * i32::from(nearby)
            + 85 * i32::from(threat.is_some())
            - allies * 12)
            .max(0);
        let refuge = if p.home == site {
            if site == 0 { 10 } else { 0 }
        } else {
            p.home
        };
        let cost = self.trip_minutes(i, refuge);
        let candidates = [
            danger + 45 - risk / 3 - cost as i32 / 3,
            fear + 100 - courage + danger / 4,
            empathy / 2 + social / 2 + allies * 20 + courage / 3 - danger / 4,
            if memory.is_some() {
                honesty / 2 + courage / 2 + loyalty / 4 + 35 - danger / 2
            } else {
                -500
            },
        ];
        let winner = (0..4).max_by_key(|&a| candidates[a]).unwrap();
        let choice = RESPONSES[winner];
        let reason = if state.noise == Some((t, cause)) {
            "A crash without a clear view"
        } else if threat.is_some() {
            "Direct threat nearby"
        } else if nearby {
            "Recognised suspect nearby"
        } else if blood {
            "Bloody scene"
        } else if memory.is_some() {
            "Sudden death"
        } else {
            "Physical danger"
        };
        let response = Response {
            at: t,
            choice: choice.into(),
            danger,
            suspect_present: nearby,
            threatened: threat.is_some(),
            allies,
            escape_minutes: cost,
            candidates,
            interrupted: state
                .interrupted
                .clone()
                .unwrap_or_else(|| p.activity.clone()),
            reason: reason.into(),
        };
        let observed = state
            .memories
            .back()
            .filter(|m| m.site == site)
            .map_or(0, |m| m.observed);
        let id = self.record(
            i,
            None,
            choice,
            &[cause, if cause != observed { observed } else { 0 }],
        );
        self.events.back_mut().unwrap().response = Some(Box::new(response.clone()));
        let state = self.situations.get_mut(&i).unwrap();
        state.interrupted = None;
        state.response = Some(response);
        state.shock_until = t + 15 + (danger + 100 - courage) as u64;
        state.work_reason = Some(format!("{reason}. Ordinary work interrupted by shock"));
        state.escape = winner == 0;
        let p = &mut self.people[i];
        p.last = id;
        p.activity = choice.into();
        p.decisions += 1;
        p.emotions[4] = danger.min(100);
        let delay = match winner {
            0 => {
                let d = self.travel(i, refuge);
                self.people[i].activity = choice.into();
                d
            }
            1 => 1 + (100 - courage) as u64 / 10,
            2 => {
                let listeners = self.present[site].clone();
                for j in listeners {
                    if j != i && self.local(i, j) {
                        self.tell(i, j, None);
                    }
                }
                2
            }
            _ => {
                if site == 10 {
                    self.report(i);
                    10
                } else {
                    self.people[i].plan = 4;
                    self.travel(i, 10)
                }
            }
        };
        self.clock.add(t + delay, i);
        true
    }
}

/// External interventions on a shared pre-incident snapshot.
pub const STUDY: [&str; 8] = [
    "control",
    "depart",
    "witness",
    "intimidate",
    "discover",
    "illness",
    "group",
    "rumour",
];
impl World {
    pub(crate) fn study_case(&mut self, case: &str) {
        self.stage(true);
        match case {
            "control" => return,
            "illness" => {
                self.damage(None, 1, 100);
                return;
            }
            "group" => {
                for i in 3..6 {
                    self.place(i, 1);
                    self.people[i].activity = "present".into();
                }
            }
            "discover" => self.place(2, 0),
            "rumour" => {
                // A witness carries the news from the forge to the workshop.
                for i in self.present[2].clone() {
                    self.place(i, 0)
                }
                for i in [0, 1, 3] {
                    self.place(i, 2);
                    self.people[i].activity = "present".into();
                }
                self.damage(Some(0), 1, 100);
                self.place(0, 0);
                self.clock.cancel(3);
                let courier = self.situations.get_mut(&3).unwrap();
                courier.pending = None;
                courier.interrupted = None;
                courier.listener = Some(2);
                let d = self.travel(3, 1);
                self.people[3].activity = "carry news".into();
                self.clock.add(self.clock.now + d, 3);
                // Hold the listener in place until the arranged meeting.
                self.clock.cancel(2);
                self.clock.add(self.clock.now + d + 1, 2);
                return;
            }
            "depart" | "intimidate" | "witness" => {}
            _ => panic!("unknown intervention"),
        }
        self.damage(Some(0), 1, 100);
        match case {
            "depart" => self.place(0, 0),
            "intimidate" => {
                self.threaten(0, 2);
            }
            "discover" => {
                self.place(0, 0);
                self.clock.cancel(2);
                let d = self.travel(2, 1);
                self.people[2].plan = 2;
                self.clock.add(self.clock.now + d, 2);
            }
            _ => {}
        }
    }
}

impl World {
    /// End short freeze/help actions before returning control to routine planning.
    pub(crate) fn regroup(&mut self, i: Id) -> bool {
        let p = &self.people[i];
        if !(matches!(p.activity.as_str(), "freeze" | "call for help")
            || self.living() && p.activity == "regroup")
        {
            return false;
        }
        let Some(state) = self.situations.get(&i) else {
            return false;
        };
        if state.shock_until <= self.clock.now {
            return false;
        }
        let end = state.shock_until;
        if self.living() {
            return self.reconsider(i, end);
        }
        let exit = if p.home == p.site { 0 } else { p.home };
        let parent = p.last;
        if state.response.as_ref().is_some_and(|r| r.danger > 50) && exit != p.site {
            let id = self.record(i, None, "take shelter", &[parent]);
            self.people[i].last = id;
            self.situations.get_mut(&i).unwrap().escape = true;
            let cost = self.travel(i, exit);
            self.clock.add(self.clock.now + cost, i);
        } else {
            self.people[i].activity = "regroup".into();
            self.clock.add(end, i);
        }
        true
    }
}
