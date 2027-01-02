//! A single village-owned bakery. Other employers and undelivered goods
//! remain public. Reservations are claims on existing stock, never copies.
use super::*;
#[derive(Clone, Copy, Serialize, Deserialize, Default)]
pub struct Terms {
    pub wage: i64,
    pub fee: i64,
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Bakery {
    #[serde(flatten)]
    pub accounts: Enterprise,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workshop: Option<Enterprise>,
    pub notices: bool,
    pub bargain: bool,
    pub prices: bool,
    pub lessons: bool,
    pub households: bool,
    pub signed: u64,
    pub refused: u64,
    pub raises: u64,
    pub fees: i64,
    pub support: i64,
    pub cautious: u64,
    pub outbid: u64,
    pub beginner: u64,
    pub dispatches: u64,
}
impl std::ops::Deref for Bakery {
    type Target = Enterprise;
    fn deref(&self) -> &Enterprise {
        &self.accounts
    }
}
impl std::ops::DerefMut for Bakery {
    fn deref_mut(&mut self) -> &mut Enterprise {
        &mut self.accounts
    }
}
impl World {
    pub fn open_bakery(&mut self) {
        assert!(self.skills().is_some() && self.bakery().is_none());
        let capital = (self.treasury / 4).min(600);
        self.treasury -= capital;
        self.school().bakery = Some(Bakery {
            accounts: Enterprise {
                capital,
                till: capital,
                ..Default::default()
            },
            notices: true,
            bargain: true,
            prices: true,
            lessons: true,
            households: true,
            ..Default::default()
        });
    }
    pub fn bakery(&self) -> Option<&Bakery> {
        self.skills()?.bakery.as_ref()
    }
    pub fn bakery_mut(&mut self) -> &mut Bakery {
        self.school().bakery.as_mut().unwrap()
    }
    // Both parties use the public market price. Scarce fuel is worth more
    // to a working oven than to a board maker when bread is running low.
    pub fn input_quote(&self, g: Id) -> i64 {
        if self.bakery().is_some_and(|b| b.prices) {
            1 + i64::from(self.stock[g] < 50) + i64::from(self.stock[g] < 10)
        } else {
            1
        }
    }
    pub(crate) fn wood_bid(&self) -> i64 {
        let Some(b) = self.bakery() else { return 0 };
        if !b.prices {
            return 1;
        }
        let s = self.society.as_ref().unwrap();
        if s.wood_waiting >= 32 {
            return 0;
        }
        if s.wood_waiting < 10 || self.stock[0] < 100 {
            3
        } else {
            1
        }
    }
    pub(crate) fn board_outbid(&self) -> bool {
        if self.enterprise(1).is_some() {
            return false;
        }
        self.bakery().is_some_and(|b| b.prices)
            && self.stock[7] > 0
            && self.input_quote(7) > 2
            && self.wood_bid() > 2
            && self.free_till() >= 3
    }
    fn active(&self, g: Id) -> impl Iterator<Item = Shift> + '_ {
        self.skills()
            .into_iter()
            .flat_map(|s| s.students.iter().enumerate())
            .filter_map(move |(k, a)| {
                a.shift.filter(|x| {
                    x.g == g
                        && x.end >= self.clock.now
                        && self.people[k].health > 0
                        && (k == 0 || self.people[k].activity == "practising")
                })
            })
    }
    pub fn obligations(&self, g: Id) -> i64 {
        if g == 1 {
            return 0;
        }
        if self.bakery().is_none() {
            return 0;
        }
        self.active(g).map(|x| x.terms.wage + x.terms.fee).sum()
    }
    fn free_till(&self) -> i64 {
        self.available(0)
    }
    pub(crate) fn room_for_baker(&self, wage: i64) -> bool {
        if self.bakery().is_none() {
            return true;
        }
        let s = self.society.as_ref().unwrap();
        self.free_till() >= wage
            && s.wood_waiting.min(s.flour_waiting) > self.active(0).count() as i64
    }
    pub(crate) fn bakery_sale(&mut self, n: i64) {
        self.firm_sale(0, n)
    }
    pub(crate) fn bakery_pay(&mut self, n: i64) {
        self.firm_cost(0, 0, n)
    }
    pub(crate) fn purchase_input(&mut self, g: Id, n: i64) -> i64 {
        if self.bakery().is_none() || n == 0 {
            return n;
        }
        let firms = self.enterprise(1).is_some();
        let price = if g == 7 && firms {
            let Some(p) = self.timber_price(0) else {
                self.bakery_mut().office.as_mut().unwrap().rejected += 1;
                return 0;
            };
            p
        } else {
            self.input_quote(g)
        };
        if g == 7 && !firms && price > self.wood_bid() {
            return 0;
        }
        let units = n.min((self.free_till() - if firms { 2 } else { 0 }).max(0) / price);
        self.firm_cost(0, price * units, 0);
        units
    }
    fn family(&self, i: Id) -> Id {
        match self.society.as_ref().unwrap().families[i] {
            House::Kin(k) | House::Dependent(k) => k,
            _ => i,
        }
    }
    pub(super) fn exposed(&self, i: Id) -> bool {
        let p = &self.people[i];
        let mouths = 1 + self
            .society
            .as_ref()
            .unwrap()
            .families
            .iter()
            .enumerate()
            .filter(|(k, h)| matches!(h,House::Dependent(j) if *j==i) && self.people[*k].health > 0)
            .count() as i64;
        p.coins / self.price(0) + i64::from(p.inventory[0]) < mouths
    }
    pub(crate) fn family_help(&mut self, i: Id) {
        // A town family can quote the exact shortfall only at the market.
        if self.town.is_some() && self.people[i].site != 0 {
            return;
        }
        if !(self.town.as_ref().is_some_and(|a| a.community)
            || self.bakery().is_some_and(|b| b.households))
            || self.people[i].hunger < 80
            || !self.exposed(i)
            || self.people[i].inventory[0] > 0
        {
            return;
        }
        let gap = self.price(0) - self.people[i].coins;
        if gap <= 0 {
            return;
        }
        let head = self.family(i);
        if let Some(j) = (1..self.people.len()).find(|&j| {
            j != i
                && self.family(j) == head
                && self.local(i, j)
                && self.people[j].activity != "sleep"
                && self.people[j].coins >= gap + 2 * self.price(0)
        }) {
            assert!(self.ledger.between(
                self.clock.now,
                economy::Reason::FamilyHelp,
                &mut self.people,
                j,
                i,
                economy::Asset::Coin,
                gap,
                None
            ));
            if let Some(a) = &mut self.town {
                a.support += gap;
                self.society.as_mut().unwrap().notes[i] =
                    format!("{} helped pay for bread", self.people[j].name);
            } else {
                self.bakery_mut().support += gap;
            }
            self.record(j, Some(i), "covered a family member's bread shortfall", &[]);
        }
    }
    // Posting combines the employer's capacity and market demand. No future
    // resource renewals or private wealth appear on the public board.
    fn places(&self, g: Id) -> i64 {
        let c = self.production.as_ref().unwrap();
        let s = self.society.as_ref().unwrap();
        let raw = match g {
            0 => s
                .wood_waiting
                .min(s.flour_waiting)
                .min((100 - self.stock[0]).max(0).div_euclid(14) + 1),
            4 => self.stock[3],
            3 | 7 => {
                let r = &c.resources[if g == 7 { "woodland" } else { "fields" }];
                if self.clock.now / DAY > c.last_day {
                    i64::from((r.available + r.daily).min(r.capacity))
                } else {
                    i64::from(r.available)
                }
            }
            _ => 0,
        };
        raw - self.active(g).count() as i64
    }
    pub fn posted(&self, g: Id) -> bool {
        let Some(b) = self.bakery() else { return false };
        CHAIN.contains(&g)
            && self.stock[g] < (if g == 0 { 100 } else { 50 })
            && self.places(g) > 0
            && (if g == 0 {
                self.free_till() >= 1
            } else {
                self.treasury >= 1
            })
            && b.notices
    }
    pub fn board(&self) -> String {
        let jobs = CHAIN
            .into_iter()
            .filter(|&g| self.posted(g))
            .map(|g| JOBS[g])
            .collect::<Vec<_>>();
        format!(
            "Open work: {}. Wood {} · flour {} coins per unit.",
            if jobs.is_empty() {
                "none".into()
            } else {
                jobs.join(", ")
            },
            self.input_quote(7),
            self.input_quote(4)
        )
    }
    pub(super) fn offer_terms(&self, i: Id, g: Id, taught: bool) -> Option<Terms> {
        let b = self.bakery()?;
        let level = self.level(i, g);
        let skilled = level >= 12;
        let scarce = self.stock[g] < if g == 0 { 50 } else { 10 };
        let fee = i64::from(taught && b.lessons);
        let mut wage = 1 + i64::from(skilled) + i64::from(level >= 100);
        if b.bargain {
            // Worker counters from experience and the need to cover supper. The
            // employer caps pay at the expected batch value after posted input costs.
            // A scarce oven slot goes to an experienced applicant already
            // on the way. Never require a professional to exist.
            if g == 0
                && !skilled
                && !taught
                && self.places(g) == 1
                && self.skills()?.students.iter().enumerate().any(|(j, a)| {
                    j != i
                        && a.trip == Some(g)
                        && self.people[j].health > 0
                        && self.people[j].destination == Some(SITES[g])
                        && self.level(j, g) >= 12
                })
            {
                return None;
            }
            let risk = b.households && self.exposed(i);
            let ask = wage + i64::from((skilled && scarce) || risk);
            let margin = match g {
                0 => 14 - self.input_quote(7) - self.input_quote(4),
                4 => 5 - self.input_quote(3),
                _ => 5,
            };
            let ceiling = (margin
                * (if skilled {
                    9
                } else if taught {
                    6
                } else {
                    3
                })
                / 10
                + i64::from(scarce)
                - fee)
                .max(1);
            wage = ask.min(ceiling);
            if wage < ask && (risk || wage < 2 && skilled) {
                return None;
            }
        }
        if g == 0 && !self.room_for_baker(wage + fee) || g != 0 && self.treasury < wage + fee {
            return None;
        }
        Some(Terms { wage, fee })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> World {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.boundary = Some(Box::default());
        w.productive();
        w.livelihoods();
        w.enable_skills(Mode::Combined);
        let money = w.accounts().0;
        w.open_bakery();
        assert_eq!(money, w.accounts().0);
        w.stock[0] = 5;
        let s = w.society.as_mut().unwrap();
        s.flour_waiting = 1;
        s.wood_waiting = 1;
        for i in [1, 2] {
            w.place(i, 9);
            w.clock.cancel(i);
            w.people[i].coins = 10;
        }
        w
    }
    #[test]
    fn reserve_last_batch_across_reload() {
        let mut w = town();
        assert!(w.posted(0));
        assert!(w.begin_shift(1, 0));
        assert!(!w.posted(0));
        assert!(!w.begin_shift(2, 0));
        assert!(!w.room_for_baker(1));
        let mut restored: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert!(!restored.room_for_baker(1));
        restored.people[1].activity = "flee".into();
        assert!(restored.room_for_baker(1));
        let cash = w.accounts().0;
        let x = w.school().students[1].shift.take().unwrap();
        w.clock.now = x.end;
        w.finish_shift(1, x);
        let b = w.bakery().unwrap();
        b.check();
        assert_eq!(
            w.accounts().0,
            cash + w.boundary.as_ref().unwrap().receipts.iter().sum::<i64>()
        );
        assert_eq!(w.society.unwrap().wood_waiting, 0);
    }
    #[test]
    fn carpenter_can_use_wood_when_bakery_cannot_bid() {
        let mut w = town();
        w.stock[7] = 8;
        assert!(w.board_outbid());
        assert_eq!(w.input_quote(7), 3);
        let before = w.accounts().0;
        assert_eq!(w.purchase_input(7, 1), 1);
        assert_eq!(w.accounts().0, before);
        assert_eq!(w.bakery().unwrap().inputs, 3);
        w.bakery_mut().till = 0;
        assert!(!w.board_outbid());
        assert_eq!(w.purchase_input(7, 1), 0);
        assert!(!w.begin_shift(1, 0));
    }
    #[test]
    fn skill_and_food_budget_change_contract() {
        let mut w = town();
        let low = w.offer_terms(1, 0, false).unwrap().wage;
        w.production.as_mut().unwrap().workers[1].practice[0] = 15;
        w.school().students[1].craft[0].recent = 15;
        assert!(w.offer_terms(1, 0, false).unwrap().wage > low);
        w.people[2].coins = 0;
        w.people[2].inventory[0] = 0;
        assert_eq!(w.offer_terms(2, 0, false).unwrap().wage, low + 1);
    }
    #[test]
    fn family_support_requires_contact_and_protects_reserve() {
        let mut w = town();
        w.society.as_mut().unwrap().families[2] = House::Dependent(1);
        w.society.as_mut().unwrap().families[1] = House::Head;
        w.people[1].activity = "visit".into();
        w.people[2].coins = 0;
        w.people[2].inventory[0] = 0;
        w.people[2].hunger = 100;
        let price = w.price(0);
        w.people[1].coins = price * 3;
        w.place(2, 0);
        w.place(1, 7);
        w.family_help(2);
        assert_eq!(w.people[2].coins, 0);
        w.place(1, 0);
        let money = w.accounts().0;
        w.family_help(2);
        w.family_help(2);
        assert_eq!(w.people[2].coins, price);
        assert_eq!(w.people[1].coins, price * 2);
        assert_eq!(money, w.accounts().0);
    }
    #[test]
    fn teaching_fee_requires_uninterrupted_lesson() {
        let mut w = town();
        w.place(4, 9);
        w.people[4].job = 0;
        w.people[4].activity = "work".into();
        w.production.as_mut().unwrap().workers[4].practice[0] = 40;
        w.school().students[4].craft[0].recent = 40;
        w.clock.cancel(4);
        w.clock.add(w.clock.now + 50, 4);
        let opening = w.people[4].coins;
        assert!(w.begin_shift(1, 0));
        let x = w.school().students[1].shift.take().unwrap();
        assert_eq!(x.terms.fee, 1);
        w.clock.now = x.end;
        let mut lost = w.clone();
        lost.clock.cancel(4);
        lost.finish_shift(1, x);
        assert_eq!(lost.people[4].coins, opening);
        w.finish_shift(1, x);
        assert_eq!(w.people[4].coins, opening + 1);
        w.bakery().unwrap().check();
    }
}
