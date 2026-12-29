//! Private testimony and personal decisions. Only settlement reads another bag.
use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Lead {
    pub who: Id,
    pub source: Id,
    pub at: u64,
    pub confidence: i32,
}
impl Lead {
    fn strength(self, t: u64) -> i32 {
        self.confidence - (t.saturating_sub(self.at) / 20).min(100) as i32
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mind {
    pub clues: Vec<Lead>,
    pub note: String,
}
impl Mind {
    fn learn(&mut self, c: Lead, t: u64) {
        if c.strength(t) < 20 {
            return;
        }
        self.clues.retain(|x| x.strength(t) >= 20);
        if let Some(old) = self.clues.iter_mut().find(|x| x.who == c.who) {
            if old.strength(t) >= c.strength(t) {
                return;
            }
            *old = c;
        } else {
            self.clues.push(c);
        }
        self.clues.sort_by_key(|x| std::cmp::Reverse(x.strength(t)));
        self.clues.truncate(12);
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Scarcity {
    pub minds: Vec<Mind>,
    pub mode: String,
}
impl World {
    pub fn begin_survival(&mut self, mode: &str) {
        self.scarcity = Some(Scarcity {
            minds: vec![Mind::default(); self.people.len()],
            mode: mode.into(),
        });
    }
    pub(crate) fn seen_loaf(&mut self, j: Id) {
        if self.scarcity.is_none() || j == 0 {
            return;
        }
        for i in 1..self.people.len() {
            if i != j && self.local(i, j) && self.people[i].activity != "sleep" {
                let t = self.clock.now;
                self.scarcity.as_mut().unwrap().minds[i].learn(
                    Lead {
                        who: j,
                        source: j,
                        at: t,
                        confidence: 90,
                    },
                    t,
                );
            }
        }
    }
}
#[test]
fn evidence_fades_and_stays_bounded() {
    let mut m = Mind::default();
    for who in 0..20 {
        m.learn(
            Lead {
                who,
                source: who,
                at: 0,
                confidence: 90,
            },
            0,
        );
    }
    assert_eq!(m.clues.len(), 12);
    assert!(m.clues[0].strength(2 * DAY) < 20);
}
