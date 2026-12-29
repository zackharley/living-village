//! Private testimony and personal decisions. Only settlement reads another bag.
use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct LoafLead {
    pub who: Id,
    pub source: Id,
    pub at: u64,
    pub confidence: i32,
}
impl LoafLead {
    fn strength(self, t: u64) -> i32 {
        self.confidence - (t.saturating_sub(self.at) / 20).min(100) as i32
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mind {
    pub clues: Vec<LoafLead>,
    pub note: String,
}
impl Mind {
    fn learn(&mut self, c: LoafLead, t: u64) {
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
                    LoafLead {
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
            LoafLead {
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
impl World {
    pub(crate) fn pass_word(&mut self, i: Id, j: Id) {
        let Some(s) = &mut self.scarcity else { return };
        let t = self.clock.now;
        if j == 0 || self.people[j].activity == "sleep" {
            return;
        }
        let Some(mut c) = s.minds[i]
            .clues
            .iter()
            .find(|c| c.who != j && c.source != j && c.strength(t) >= 40)
            .copied()
        else {
            return;
        };
        let trust = self.people[j]
            .ties
            .iter()
            .find(|l| l.other == i)
            .map_or(38, |l| l.trust);
        if trust < 25 {
            return;
        }
        let mut lie = false;
        if self.people[i].traits[0] < 20 && draw(self.seed, t, i, 801) % 3 == 0 {
            if let Some(tie) = self.people[i]
                .ties
                .iter()
                .find(|l| l.other != 0 && l.other != j && l.other != i && l.other != c.who)
            {
                c.who = tie.other;
                lie = true;
            }
        }
        c.source = i;
        c.confidence = (c.confidence - 12).min(trust + 15);
        if c.strength(t) < 20 {
            return;
        }
        s.minds[j].learn(c, t);
        self.record(
            i,
            Some(j),
            if lie { "misdirection" } else { "word of bread" },
            &[],
        );
    }
}
#[test]
fn hearsay_does_not_overwrite_a_stronger_sighting() {
    let mut m = Mind::default();
    let c = LoafLead {
        who: 3,
        source: 3,
        at: 0,
        confidence: 90,
    };
    m.learn(c, 0);
    m.learn(
        LoafLead {
            source: 2,
            confidence: 55,
            ..c
        },
        12,
    );
    assert_eq!(m.clues[0].source, 3);
}
