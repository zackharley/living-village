//! Each complaint points to an incident and an original witness.
use super::*;
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Account {
    pub incident: u64,
    pub at: u64,
    pub suspect: Id,
    pub victim: Id,
    pub source: Id,
    pub act: String,
    pub filed: bool,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Justice {
    pub accounts: Vec<VecDeque<Account>>,
    pub docket: VecDeque<Account>,
    pub omitted: u64,
    pub next: Vec<u64>,
    pub notices: Vec<String>,
}
impl World {
    pub fn enable_justice(&mut self) {
        let n = self.people.len();
        self.justice.get_or_insert_with(|| Justice {
            accounts: vec![VecDeque::new(); n],
            next: vec![0; n],
            notices: vec![String::new(); n],
            ..Default::default()
        });
    }
    fn retain_account(&mut self, i: Id, a: Account) {
        let court = self.justice.as_mut().unwrap();
        let q = &mut court.accounts[i];
        if q.len() == 12 {
            q.pop_front();
            court.omitted += 1;
        }
        let link = self.people[i].tie(a.suspect);
        let cost = if i == a.source { 35 } else { 10 };
        link.trust = (link.trust - cost).max(0);
        link.resentment = (link.resentment + cost).min(100);
        q.push_back(a);
    }
    pub(crate) fn witness(&mut self, incident: u64, suspect: Id, victim: Id, act: &str) {
        if self.justice.is_none() {
            return;
        }
        for i in usize::from(self.society.is_none())..self.people.len() {
            if i == suspect
                || self.people[i].activity == "sleep"
                || !self.local(i, suspect)
                || (i != victim && !self.local(i, victim))
            {
                continue;
            }
            self.retain_account(
                i,
                Account {
                    incident,
                    at: self.clock.now,
                    suspect,
                    victim,
                    source: i,
                    act: act.into(),
                    filed: false,
                },
            );
            if self.people[suspect].employer == Some(i) && act == "attack" {
                self.people[suspect].employer = None;
                self.record(i, Some(suspect), "dismissal", &[incident]);
            }
        }
    }
    pub(crate) fn avoid(&self, i: Id, j: Id) -> Option<u64> {
        self.justice.as_ref()?.accounts[i]
            .iter()
            .rev()
            .find(|a| a.suspect == j && self.clock.now - a.at < DAY)
            .map(|a| a.incident)
    }
    pub(crate) fn household(&mut self, i: Id) {
        let Some(court) = &self.justice else { return };
        let p = &self.people[i];
        if p.site != p.home || p.destination.is_some() || p.activity == "sleep" {
            return;
        }
        let Some(a) = court.accounts[i]
            .iter()
            .rev()
            .find(|a| a.source == i && self.clock.now - a.at < DAY)
        else {
            return;
        };
        let Some(j) = (1..self.people.len()).find(|&j| {
            j != i
                && j != a.suspect
                && self.people[j].home == p.home
                && self.people[j].activity != "sleep"
                && self.local(i, j)
                && !court.accounts[j].iter().any(|b| {
                    b.incident == a.incident
                        || b.suspect == a.suspect && self.clock.now - b.at < DAY
                })
        }) else {
            return;
        };
        let mut a = a.clone();
        a.filed = false;
        self.record(i, Some(j), "household warning", &[a.incident]);
        self.retain_account(j, a);
    }
    pub(crate) fn complain(&mut self, i: Id) -> bool {
        let Some(court) = &mut self.justice else {
            return false;
        };
        let p = &self.people[i];
        let t = self.clock.now;
        if (i == 0 && (self.society.is_none() || p.site != 10))
            || p.destination.is_some()
            || p.hunger >= 100
            || p.fatigue >= 100
            || t < court.next[i]
            || (i != 0 && p.traits[0] + p.traits[2] < 90)
        {
            return false;
        }
        let Some(a) = court.accounts[i]
            .iter_mut()
            .rev()
            .find(|a| a.source == i && !a.filed && t - a.at < DAY)
        else {
            return false;
        };
        if p.site != 10 {
            if p.activity != "visit" && p.activity != "taking a break" {
                return false;
            }
            let delay = self.travel(i, 10);
            self.clock.add(t + delay, i);
            return true;
        }
        a.filed = true;
        let a = a.clone();
        court.next[i] = t + DAY / 2;
        let confirmed = court
            .docket
            .iter()
            .filter(|b| b.incident == a.incident && b.source != i)
            .count()
            == 1;
        if court.docket.len() == 128 {
            court.docket.pop_front();
            court.omitted += 1;
        }
        court.docket.push_back(a.clone());
        court.notices[i] = format!("Reported {} at the Hall", self.people[a.suspect].name);
        if self.society.is_some() {
            for k in 1..self.people.len() {
                if k != i && self.local(k, i) && self.people[k].activity != "sleep" {
                    self.society.as_mut().unwrap().known_reporters[k].insert(i);
                }
            }
        }
        self.record(i, Some(a.suspect), "complaint", &[a.incident]);
        if confirmed {
            self.record(i, Some(a.suspect), "corroborated", &[a.incident]);
        }
        if i != 0 {
            self.schedule_task(i, "filing complaint", 15);
        }
        true
    }
    pub fn justice_report(&self, i: Id) -> String {
        let Some(c) = &self.justice else {
            return String::new();
        };
        let mut note = format!(
            "Hall filings {} · records dropped {}\n{}",
            c.docket.len(),
            c.omitted,
            c.notices[i]
        );
        for a in c.accounts[i].iter().rev().take(3) {
            note += &format!(
                "\n{} · {} · {} against {}{}",
                if a.source == i {
                    "Saw".into()
                } else {
                    format!("Via {}", self.people[a.source].name)
                },
                a.act,
                self.people[a.suspect].name,
                self.people[a.victim].name,
                if a.filed { " · filed" } else { "" }
            );
        }
        note
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn village() -> World {
        let mut w = World::new(7, 50);
        w.enable_justice();
        for i in 1..=5 {
            w.place(i, 0);
            let p = &mut w.people[i];
            p.activity = "visit".into();
            p.traits[0] = 90;
            p.traits[2] = 90;
            p.hunger = 10;
            p.fatigue = 10;
        }
        w
    }
    #[test]
    fn warning_cannot_be_filed_and_silent_theft_is_private() {
        let mut w = village();
        w.people[4].activity = "sleep".into();
        w.place(5, 10);
        w.record(2, Some(3), "bread theft", &[]);
        assert!(w.avoid(1, 2).is_none());
        assert!(w.damage(Some(2), 3, 25));
        assert!(w.avoid(1, 2).is_some());
        assert_eq!(w.people[2].employer, None);
        assert!(w.avoid(4, 2).is_none() && w.avoid(5, 2).is_none());
        let home = w.people[1].home;
        w.people[5].home = home;
        w.place(1, home);
        w.place(5, home);
        w.household(1);
        assert!(w.avoid(5, 2).is_some());
        w.place(5, 10);
        assert!(!w.complain(5));
        w.place(1, 10);
        assert!(w.complain(1));
        assert!(!w.complain(1));
        w.place(3, 10);
        assert!(w.complain(3));
        assert_eq!(
            w.events.iter().filter(|e| e.kind == "corroborated").count(),
            1
        );
        w.clock.now += DAY;
        assert!(w.avoid(5, 2).is_none());
    }
    #[test]
    fn memory_is_bounded_and_reports_eviction() {
        let mut w = village();
        for _ in 0..13 {
            assert!(w.threaten(2, 3));
        }
        let c = w.justice.unwrap();
        assert_eq!(c.accounts[1].len(), 12);
        assert!(c.omitted > 0);
    }
}
