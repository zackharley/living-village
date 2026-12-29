//! Additional rules enabled only for the living village and matched trials.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Society {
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
