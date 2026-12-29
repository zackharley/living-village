//! Additional rules enabled only for the living village and matched trials.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Society {
    pub start: u64,
    pub shock: String,
    pub notes: Vec<String>,
    pub reconsidered: u64,
    pub known_reporters: Vec<BTreeSet<Id>>,
}
impl World {
    pub fn settle(&mut self, shock: &str) {
        self.society = Some(Society {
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
