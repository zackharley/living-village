//! Experimental bread-chain work. An occupation is not a licence to attempt a task.
mod orders;
use super::*;
pub use orders::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mode {
    Return,
    Open,
    Practice,
    Teaching,
    Combined,
}
impl Mode {
    fn learns(self) -> bool {
        matches!(self, Self::Practice | Self::Combined)
    }
    fn teaches(self) -> bool {
        matches!(self, Self::Teaching | Self::Combined)
    }
}
const CHAIN: [Id; 4] = [0, 7, 4, 3];
fn difficulty(g: Id) -> u32 {
    match g {
        0 => 45,
        4 => 35,
        7 => 20,
        _ => 25,
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Craft {
    pub knowledge: u32,
    pub last: Option<u64>,
    pub recent: u32,
    pub retry_after: u64,
    pub misses: u8,
}
impl Craft {
    pub fn effective(&self, mastery: u32, t: u64) -> u32 {
        let idle = self.last.map_or(0, |at| t.saturating_sub(at) / DAY);
        let rust = idle.saturating_sub(7).min(30) as u32;
        mastery.saturating_sub(
            (mastery.saturating_sub(self.recent) / 2).max(mastery.min(60) * rust / 60),
        )
    }
    pub(crate) fn learn(&mut self, mastery: &mut u32, t: u64, taught: bool) {
        let current = self.effective(*mastery, t);
        let rusty = current < *mastery;
        let gain = if taught { 3 } else { 1 };
        *mastery = mastery.saturating_add(gain);
        self.recent = (*mastery).min(current + gain + u32::from(rusty) * 3);
        self.knowledge = (self.knowledge + if taught { 4 } else { 1 }).min(20);
        self.last = Some(t);
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Shift {
    #[serde(default)]
    terms: Terms,
    g: Id,
    end: u64,
    teacher: Option<(Id, u64)>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Student {
    pub craft: [Craft; 12],
    trip: Option<Id>,
    shift: Option<Shift>,
    retry: u64,
    pub note: String,
    pub earnings: i64,
    pub attempts: u64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Skills {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bakery: Option<Bakery>,
    pub mode: Mode,
    pub students: Vec<Student>,
    pub attempts: [u64; 12],
    pub failed: [u64; 12],
    pub partial: [u64; 12],
    pub taught: u64,
    pub returns: u64,
    pub blocked: u64,
    pub graduated: u64,
    pub claim_minutes: u64,
    pub remember_blocks: bool,
    posted_until: [u64; 12],
}
impl World {
    pub fn enable_skills(&mut self, mode: Mode) {
        assert!(self.living_book().is_some() && self.boundary.is_some());
        let c = self.production.as_mut().unwrap();
        // Player has no assigned trade in the RPG. Ignore the generated job slot.
        c.workers[0].practice = [0; 12];
        let mut students = vec![Student::default(); self.people.len()];
        for (i, s) in students.iter_mut().enumerate() {
            for g in CHAIN {
                let level = c.workers[i].practice[g];
                s.craft[g].recent = level;
                if level > 0 {
                    s.craft[g].last = Some(self.clock.now);
                }
            }
        }
        c.skills = Some(Box::new(Skills {
            bakery: None,
            mode,
            students,
            attempts: [0; 12],
            failed: [0; 12],
            partial: [0; 12],
            taught: 0,
            returns: 0,
            blocked: 0,
            graduated: 0,
            claim_minutes: 0,
            remember_blocks: true,
            posted_until: [0; 12],
        }));
    }
    pub fn skills(&self) -> Option<&Skills> {
        self.production.as_ref()?.skills.as_deref()
    }
    fn school(&mut self) -> &mut Skills {
        self.production
            .as_mut()
            .unwrap()
            .skills
            .as_deref_mut()
            .unwrap()
    }
    pub(crate) fn practice_required(&self, g: Id) -> bool {
        CHAIN.contains(&g)
            && self
                .skills()
                .is_some_and(|s| s.mode.learns() || s.mode.teaches())
    }
    fn level(&self, i: Id, g: Id) -> u32 {
        let c = self.production.as_ref().unwrap();
        c.skills.as_ref().unwrap().students[i].craft[g]
            .effective(c.workers[i].practice[g], self.clock.now)
    }
    fn able(&self, i: Id, g: Id) -> bool {
        let p = &self.people[i];
        (i != 0 || self.at_station())
            && p.health > 0
            && p.destination.is_none()
            && p.site == SITES[g]
            && self.work_block(i).is_none()
    }
    fn mentor(&self, i: Id, g: Id) -> Option<(Id, u64)> {
        let s = self.skills()?;
        if !s.mode.teaches() || self.level(i, g) >= 12 {
            return None;
        }
        self.clock.entries.iter().find_map(|&(until, ticket, j)| {
            (until >= self.clock.now + 25
                && j != 0
                && self.people[j].job == g
                && self.people[j].activity == "work"
                && self.local(i, j)
                && self.level(j, g) >= 30
                && !s
                    .students
                    .iter()
                    .any(|a| a.shift.is_some_and(|x| x.teacher == Some((j, ticket)))))
            .then_some((j, ticket))
        })
    }
    fn eligible(&self, i: Id, g: Id) -> bool {
        let Some(s) = self.skills() else { return false };
        CHAIN.contains(&g)
            && (s.mode != Mode::Return
                || self.production.as_ref().unwrap().workers[i].practice[g] >= 12)
    }
    pub(crate) fn seek_shift(&mut self, i: Id) -> bool {
        let Some(s) = self.skills() else { return false };
        let p = &self.people[i];
        let t = self.clock.now;
        if i == 0
            || p.health == 0
            || p.destination.is_some()
            || p.fatigue >= 110
            || s.students[i].retry > t
            || self.work_block(i).is_some()
            || p.hunger >= 95 && p.inventory[0] > 0
        {
            return false;
        }
        if let Some((g, _)) = self.society.as_ref().unwrap().training[i] {
            if self.practice_required(g)
                && p.site == SITES[g]
                && t >= s.students[i].craft[g].retry_after
            {
                return self.begin_shift(i, g);
            }
            return false;
        }
        // Only local market observations. An empty shelf raises the value of a shift.
        if p.site != 0
            || !(6..22).contains(&(t % DAY / 60))
            || matches!(
                p.activity.as_str(),
                "preparing meal" | "gathering materials"
            )
        {
            return false;
        }
        let n = self.people.len() as i64;
        let risk = s.bakery.as_ref().is_some_and(|b| b.households) && self.exposed(i);
        let mut passed = false;
        let pick = CHAIN
            .into_iter()
            .filter(|&g| {
                (!s.bakery.as_ref().is_some_and(|b| b.notices) || self.posted(g))
                    && g != p.job
                    && self.eligible(i, g)
                    && t >= s.posted_until[g]
                    && t >= s.students[i].craft[g].retry_after
            })
            .filter_map(|g| {
                let threshold = if g == 0 { n * 2 } else { n };
                let shortage = threshold - self.stock[g];
                if shortage <= 0 {
                    return None;
                }
                if risk && self.level(i, g) < 12 && p.hunger < 110 {
                    passed = true;
                    return None;
                }
                let score = shortage * 100 / threshold
                    + self.level(i, g).min(40) as i64
                    + if g == 0 { p.hunger as i64 / 4 } else { 0 };
                Some((score, g))
            })
            .max();
        if passed && pick.is_none() {
            self.bakery_mut().cautious += 1;
        }
        let Some((_, g)) = pick else {
            return false;
        };
        // Optional experiment with a single public claim per trade. It expires even if the
        // volunteer is interrupted. It neither reserves inputs nor creates pay.
        let until = t + self.skills().unwrap().claim_minutes;
        self.school().posted_until[g] = until;
        if self.bakery().is_some() {
            self.bakery_mut().dispatches += 1;
        }
        self.school().students[i].trip = Some(g);
        let delay = self.travel(i, SITES[g]);
        self.clock.add(t + delay, i);
        true
    }
    pub(crate) fn begin_shift(&mut self, i: Id, g: Id) -> bool {
        if !self.eligible(i, g)
            || !self.able(i, g)
            || self.skills().unwrap().students[i].shift.is_some()
        {
            return false;
        }
        let teacher = self.mentor(i, g);
        let mut terms = Terms::default();
        if self.bakery().is_some() {
            let Some(deal) = self.offer_terms(i, g, teacher.is_some()) else {
                self.bakery_mut().refused += 1;
                let retry = self.clock.now + 120;
                let a = &mut self.school().students[i];
                a.retry = retry;
                a.note = format!("No agreement for {} work", JOBS[g]);
                return false;
            };
            terms = deal;
            let level = self.level(i, g);
            let b = self.bakery_mut();
            b.signed += 1;
            b.beginner += u64::from(level < 12);
            b.raises +=
                u64::from(terms.wage > 1 + i64::from(level >= 12) + i64::from(level >= 100));
        }
        let minutes = if teacher.is_some() {
            25
        } else if self.level(i, g) >= 12 {
            45
        } else {
            75
        };
        let end = self.clock.now + minutes;
        let a = &mut self.school().students[i];
        a.shift = Some(Shift {
            g,
            end,
            teacher,
            terms,
        });
        a.note = format!("Trying {} work for {minutes} minutes", JOBS[g]);
        if terms.wage > 0 {
            a.note
                .push_str(&format!(" · {} coins for full output", terms.wage));
        }
        if i != 0 {
            self.schedule_task(i, "practising", minutes);
        }
        true
    }
    pub(crate) fn skill_turn(&mut self, i: Id) -> bool {
        if self.skills().is_none() {
            return false;
        }
        if let Some(g) = self.school().students[i].trip.take() {
            if self.people[i].activity == "travel" && self.begin_shift(i, g) {
                return true;
            }
        }
        if let Some(x) = self.school().students[i].shift.take() {
            let t = self.clock.now;
            if t != x.end || self.people[i].activity != "practising" || !self.able(i, x.g) {
                return false;
            }
            self.finish_shift(i, x);
            self.schedule_task(i, "taking a break", 5);
            return true;
        }
        false
    }
    pub fn start_player_shift(&mut self, g: Id) -> bool {
        self.begin_shift(0, g)
    }
    pub fn player_practice(&mut self, moved: bool) {
        let Some(x) = self.skills().and_then(|s| s.students[0].shift) else {
            return;
        };
        if moved || !self.able(0, x.g) {
            let a = &mut self.school().students[0];
            a.shift = None;
            a.note = "Practice interrupted".into();
        } else if self.clock.now >= x.end {
            self.school().students[0].shift = None;
            self.finish_shift(0, x);
        }
    }
    pub fn practice_remaining(&self) -> Option<u64> {
        Some(
            self.skills()?.students[0]
                .shift?
                .end
                .saturating_sub(self.clock.now),
        )
    }
    pub fn local_craft(&self) -> Option<Id> {
        let a = &self.skills()?.students[0];
        CHAIN
            .into_iter()
            .find(|&g| a.shift.is_none() && self.eligible(0, g) && self.able(0, g))
    }
    fn finish_shift(&mut self, i: Id, x: Shift) {
        let g = x.g;
        let t = self.clock.now;
        let level = self.level(i, g);
        let taught = x.teacher.is_some_and(|(j, ticket)| {
            self.local(i, j)
                && self.people[j].activity == "work"
                && self
                    .clock
                    .entries
                    .iter()
                    .any(|&(_, id, k)| k == j && id == ticket)
        });
        if x.teacher.is_some() && !taught {
            self.school().students[i].note = "Lesson interrupted. No inputs used.".into();
            return;
        }
        let experience = self.skills().unwrap().students[i].craft[g].knowledge;
        let chance =
            (55 - difficulty(g) + level.min(16) * 5 + experience + if taught { 35 } else { 0 })
                .min(98);
        let rate = if x.terms.wage > 0 {
            Some(x.terms.wage)
        } else if g == 0 {
            self.bread_bid(i)
        } else {
            Some(if level < 12 {
                1
            } else if level >= 100 {
                3
            } else {
                2
            })
        };
        let c = self.production.as_mut().unwrap();
        let day = t / DAY;
        if day > c.last_day {
            for r in c.resources.values_mut() {
                r.refresh(day - c.last_day);
            }
            c.last_day = day;
        }
        let recipe = c.recipes.get(GOODS[g]).cloned();
        let ready = recipe
            .as_ref()
            .is_none_or(|r| c.ready(r, &self.stock, self.people[i].site));
        self.school().students[i].retry = t + 120;
        if !ready
            || rate.is_none_or(|v| {
                if g == 0 && self.bakery().is_some() {
                    !self.room_for_baker(v + x.terms.fee)
                } else {
                    v + x.terms.fee > self.treasury
                }
            })
            || !self.inputs(g)
        {
            let s = self.school();
            s.blocked += 1;
            let f = &mut s.students[i].craft[g];
            f.misses = f.misses.saturating_add(1);
            if s.remember_blocks {
                f.retry_after = t + 360 * u64::from(f.misses.min(8));
            }
            s.students[i].note = format!("No funded {} shift with inputs available", JOBS[g]);
            return;
        }
        let roll = draw(self.seed, t, i, 900 + g as u64) % 100;
        let full = roll < u64::from(chance);
        let partial = !full && roll < u64::from((chance + 20).min(99));
        let normal = recipe
            .as_ref()
            .map_or(if g == 0 { 14 } else { 5 }, |r| r.quantity);
        let units = if full {
            normal
        } else if partial {
            normal / 2
        } else {
            0
        };
        let c = self.production.as_mut().unwrap();
        if let Some(r) = recipe {
            c.consume(&r, &mut self.stock);
        }
        let mastery = &mut c.workers[i].practice[g];
        let s = c.skills.as_mut().unwrap();
        s.attempts[g] += 1;
        s.failed[g] += u64::from(units == 0);
        s.partial[g] += u64::from(partial);
        s.returns += u64::from(*mastery >= 12 && self.people[i].job != g);
        s.taught += u64::from(taught);
        let a = &mut s.students[i];
        a.attempts += 1;
        a.craft[g].misses = 0;
        if s.mode.learns() || taught {
            a.craft[g].learn(mastery, t, taught);
        }
        let wage = if full {
            rate.unwrap()
        } else {
            i64::from(partial)
        };
        self.output[g] += u64::from(units);
        let produced = self.stock[g] + i64::from(units);
        let offer = (produced - self.people.len() as i64 * 10)
            .max(1)
            .min(i64::from(units));
        let (sold, paid) = self.boundary.as_mut().unwrap().sell(g, t, offer);
        self.stock[g] = produced - sold;
        self.export_income += paid;
        self.treasury += paid - wage;
        self.people[i].coins += wage;
        if g == 0 {
            let b = c.living.as_mut().unwrap();
            if units > 0 && !b.bakers.contains(&i) {
                b.bakers.push(i);
            }
            b.replenishment = (b.replenishment - i64::from(units) + sold).max(0);
        }
        a.earnings += wage;
        let method = if taught { "Guided" } else { "Solo" };
        let product = if g == 0 { "loaves" } else { GOODS[g] };
        let coin = if wage == 1 { "coin" } else { "coins" };
        a.note = format!(
            "{method} practice · {units} {product} · {wage} {coin} · Skill {}",
            *mastery
        );
        let society = self.society.as_mut().unwrap();
        let trained_level = level + if taught { 3 } else { 1 };
        if full
            && trained_level >= 12
            && *mastery >= 12
            && society.training[i].is_some_and(|(job, _)| job == g)
        {
            society.training[i] = None;
            s.graduated += 1;
        }
        let note = a.note.clone();
        if let Some((j, _)) = x.teacher.filter(|_| x.terms.fee > 0) {
            self.treasury -= x.terms.fee;
            self.people[j].coins += x.terms.fee;
            self.bakery_mut().fees += x.terms.fee;
            self.record(j, Some(i), "earned a teaching fee", &[]);
        }
        if g == 0 {
            self.bakery_pay(wage + x.terms.fee);
            self.bakery_sale(paid);
        }
        self.record(i, x.teacher.filter(|_| taught).map(|v| v.0), &note, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn village() -> World {
        let mut w = World::archived_opening(7, true);
        w.advance(0);
        w.begin_survival("ordinary");
        w.enable_justice();
        w.inhabit("village");
        w.boundary = Some(Box::default());
        w.productive();
        w.livelihoods();
        w.enable_skills(Mode::Combined);
        w.place(1, 9);
        w.stock[0] = 0;
        let s = w.society.as_mut().unwrap();
        s.wood_waiting = 2;
        s.flour_waiting = 2;
        w
    }
    fn finish(w: &mut World) {
        let shift = w.school().students[1].shift.take().unwrap();
        w.clock.now = shift.end;
        w.finish_shift(1, shift);
    }
    #[test]
    fn failed_batch_spends_inputs_and_teaches_without_pay() {
        let mut w = village();
        w.seed = (0..1000)
            .find(|&seed| draw(seed, w.clock.now + 75, 1, 900) % 100 >= 30)
            .unwrap();
        let money = w.people[1].coins;
        assert!(w.begin_shift(1, 0));
        finish(&mut w);
        assert_eq!(w.skills().unwrap().failed[0], 1);
        assert_eq!(w.society.as_ref().unwrap().wood_waiting, 1);
        assert_eq!(w.society.as_ref().unwrap().flour_waiting, 1);
        assert_eq!(w.people[1].coins, money);
        assert_eq!(w.stock[0], 0);
        assert_eq!(w.production.as_ref().unwrap().workers[1].practice[0], 1);
        assert_eq!(w.people[1].job, 1);
    }
    #[test]
    fn missing_inputs_dont_teach_or_charge() {
        let mut w = village();
        assert!(!w.begin_shift(1, 7));
        assert!(w.begin_shift(1, 0));
        w.society.as_mut().unwrap().wood_waiting = 0;
        finish(&mut w);
        assert_eq!(w.skills().unwrap().blocked, 1);
        assert_eq!(w.level(1, 0), 0);
        assert_eq!(w.society.as_ref().unwrap().flour_waiting, 2);
        assert!(w.skills().unwrap().students[1].craft[0].retry_after > w.clock.now);
    }
    #[test]
    fn mastery_survives_rust_and_recovers_faster() {
        let mut a = Craft {
            recent: 20,
            last: Some(0),
            ..Default::default()
        };
        let mut skill = 20;
        assert_eq!(a.effective(skill, DAY), 20);
        assert_eq!(a.effective(skill, 40 * DAY), 10);
        a.learn(&mut skill, 40 * DAY, false);
        assert!(a.effective(skill, 40 * DAY) > 11);
        assert_eq!(skill, 21);
    }
    #[test]
    fn lesson_needs_uninterrupted_work_and_one_student() {
        let mut w = village();
        w.place(4, 9);
        w.people[4].job = 0;
        w.people[4].activity = "work".into();
        w.production.as_mut().unwrap().workers[4].practice[0] = 40;
        w.school().students[4].craft[0].recent = 40;
        w.clock.cancel(4);
        w.clock.add(w.clock.now + 50, 4);
        w.place(2, 9);
        assert!(w.begin_shift(1, 0));
        assert!(w.mentor(2, 0).is_none());
        let mut interrupted = w.clone();
        interrupted.clock.cancel(4);
        finish(&mut interrupted);
        assert_eq!(interrupted.level(1, 0), 0);
        assert_eq!(interrupted.society.unwrap().wood_waiting, 2);
        finish(&mut w);
        assert_eq!(w.level(1, 0), 3);
        assert_eq!(w.skills().unwrap().taught, 1);
    }
    #[test]
    fn player_cannot_duplicate_or_finish_after_leaving() {
        let mut w = village();
        w.place(0, 9);
        w.body = Some([-6., 16.]);
        assert_eq!(w.local_craft(), Some(0));
        assert!(w.start_player_shift(0));
        assert!(!w.start_player_shift(0));
        let mut restored: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        w.player_practice(true);
        assert_eq!(w.practice_remaining(), None);
        assert_eq!(w.skills().unwrap().attempts[0], 0);
        restored.clock.now += 75;
        restored.player_practice(false);
        restored.player_practice(false);
        assert_eq!(restored.skills().unwrap().attempts[0], 1);
    }
}
