//! Optional bread economy. Evidence is private, the bakery's books are not a worker oracle.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recall {
    Clear,
    Gist,
    Missing,
}

/// Elapsed minutes since the original observation. Retrieval never writes evidence.
pub fn recall(age: u64, cue: bool) -> Recall {
    if age <= DAY {
        Recall::Clear
    } else if age <= DAY * (4 + 2 * u64::from(cue)) {
        Recall::Gist
    } else {
        Recall::Missing
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Experience {
    pub trade: Id,
    pub site: Id,
    pub at: u64,
    pub net: i64,
    pub shifts: u32,
    pub failed: Option<u64>,
    pub retries: u32,
    pub recovered: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Diary {
    pub days: VecDeque<Experience>,
    pub omitted: u64,
    pub note: String,
    pub paid: i64,
    pub due: i64,
    pub payday: u64,
    pub recovery_minutes: u64,
    pub settled: u64,
    pub error: i64,
    pub pending: Option<(u64, i64, i64)>,
    pub started: Option<u64>,
    pub recoveries: u64,
    pub last_choice: Option<Comparison>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Comparison {
    pub at: u64,
    pub mentor: Id,
    pub stay: i64,
    pub change: i64,
    pub urgent: bool,
    pub took: bool,
    pub reported_at: u64,
    pub confidence: i64,
    pub tools: i64,
    pub bridge: i64,
    pub trade: Id,
}
impl Diary {
    fn observe(&mut self, t: u64, trade: Id, site: Id, net: Option<i64>) {
        if self
            .days
            .back()
            .is_none_or(|e| e.at / DAY != t / DAY || e.trade != trade || e.site != site)
        {
            if self.days.len() == 8 {
                self.days.pop_front();
                self.omitted += 1;
            }
            self.days.push_back(Experience {
                trade,
                site,
                at: t,
                ..Default::default()
            });
        }
        let e = self.days.back_mut().unwrap();
        e.at = t;
        if let Some(n) = net {
            e.net += n;
            e.shifts += 1;
            self.paid += n;
            if let Some(start) = self.started.take() {
                self.recovery_minutes += t - start;
                e.recovered = true;
                self.recoveries += 1;
            }
        } else {
            self.started.get_or_insert(t);
            e.failed.get_or_insert(t);
            e.retries += 1;
        }
    }
    // Gist retains productive vs idle, never the exact pay. A stale quote
    // loses weight even while the worker can still recall the number.
    fn forecast(&self, trade: Id, t: u64, cue: bool) -> Option<(i64, u64)> {
        let mut total = 0;
        let mut weight = 0;
        let mut newest = None;
        for e in self.days.iter().rev().filter(|e| e.trade == trade) {
            let age = t - e.at;
            let pay = match recall(age, cue) {
                Recall::Missing => continue,
                Recall::Clear => e.net,
                Recall::Gist => {
                    if e.shifts > 0 {
                        4
                    } else {
                        0
                    }
                }
            };
            let w = if age < 360 {
                4
            } else if age <= DAY {
                2
            } else {
                1
            };
            newest.get_or_insert(e.at);
            total += w * pay;
            weight += w;
        }
        newest.map(|at| (total / weight, at))
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Livelihood {
    pub diaries: Vec<Diary>,
    pub careers: bool,
    pub discount: bool,
    pub by_skill: [u64; 3],
    pub skill_pay: [i64; 3],
    pub bakery: bool,
    pub variable: bool,
    pub sales: i64,
    pub revenue: i64,
    pub declined: u64,
    pub inputs_missing: u64,
    pub wages: i64,
    pub shifts: [u64; 6],
    pub unaffordable: u64,
    pub empty: u64,
    pub deferred: bool,
    pub replace_sales: bool,
    pub replenishment: i64,
    pub day: u64,
    pub today: i64,
    pub yesterday: i64,
    pub bakers: Vec<Id>,
    pub premium: i64,
    pub sharing: bool,
    pub cart_interval: u64,
}
impl Livelihood {
    fn rollover(&mut self, t: u64) {
        let day = t / DAY;
        if day != self.day {
            self.yesterday = if day == self.day + 1 { self.today } else { 0 };
            self.today = 0;
            self.replenishment = 0;
            self.day = day;
            self.bakers.clear();
        }
    }
    // Treasury commissions a small relief reserve plus one observed day's sales.
    // Limit speculative exposure to the remaining room in that target.
    fn quote(&self, stock: i64, level: u32, people: i64, export: i64) -> Option<i64> {
        let demand = self.yesterday.max(self.today);
        // A paid sale authorizes one replacement. Unfilled tickets expire at day end.
        let gap = (people + demand - stock).max(if self.replace_sales {
            self.replenishment
        } else {
            0
        });
        if gap <= 0 && export == 0 {
            return None;
        }
        let units = (13 + i64::from(level >= 12)).min(gap.max(0));
        let margin = units + export - 2; // replacement allowance for one flour and one fuel
        let skill = i64::from(level >= 12) + i64::from(level >= 100);
        let urgent = stock < people && demand > 0;
        let rate = if self.variable {
            1 + skill + i64::from(urgent) + i64::from(urgent && self.bakers.len() < 2)
        } else {
            2
        };
        (margin >= rate || stock < people).then_some(rate)
    }
}
impl World {
    pub fn livelihoods(&mut self) {
        let c = self.production.as_mut().unwrap();
        assert!(c.living.is_none());
        c.living = Some(Box::new(Livelihood {
            diaries: vec![Diary::default(); self.people.len()],
            careers: true,
            discount: true,
            replace_sales: true,
            bakery: true,
            variable: true,
            day: self.clock.now / DAY,
            cart_interval: 180,
            sharing: true,
            ..Default::default()
        }));
    }
    pub fn living_book(&self) -> Option<&Livelihood> {
        self.production.as_ref()?.living.as_deref()
    }
    pub fn book_mut(&mut self) -> Option<&mut Livelihood> {
        self.production.as_mut()?.living.as_deref_mut()
    }
    pub(crate) fn bread_bid(&mut self, i: Id) -> Option<i64> {
        let t = self.clock.now;
        let stock = self.stock[0];
        let n = self.people.len() as i64;
        let level = self.production.as_ref()?.workers[i].practice[0];
        let export = self
            .boundary
            .as_ref()
            .and_then(|b| b.buyers[0])
            .map_or(0, |mut o| o.accept(t, 1) * i64::from(o.price));
        let cash = self.treasury;
        let b = self.book_mut().unwrap();
        b.rollover(t);
        let rate = b.quote(stock, level, n, export).filter(|&r| cash >= r);
        if rate.is_none() {
            b.declined += 1;
        }
        rate
    }
    pub(crate) fn market_visit(&mut self, price: i64, cash: i64, stock: i64) {
        let t = self.clock.now;
        if let Some(b) = self.book_mut() {
            b.rollover(t);
            if stock == 0 {
                b.empty += 1;
            } else if cash < price {
                b.unaffordable += 1;
            } else {
                b.today += 1;
                b.replenishment += 1;
                b.sales += 1;
                b.revenue += price;
            }
        }
    }
    pub(crate) fn collect_pay(&mut self, i: Id) {
        let t = self.clock.now;
        if let Some(b) = self.book_mut() {
            let d = &mut b.diaries[i];
            if let Some((end, base, estimate)) = d.pending.filter(|p| p.0 <= t) {
                d.error += (d.paid - base - estimate).abs();
                d.settled += 1;
                d.pending = None;
                debug_assert!(end <= t);
            }
            if d.due > 0 && t >= d.payday {
                self.people[i].coins += std::mem::take(&mut d.due);
            }
        }
    }
    pub(crate) fn experience(&mut self, i: Id, net: Option<i64>, gross: i64) {
        let p = &self.people[i];
        let (job, site, t) = (p.job, p.site, self.clock.now);
        let tier = if job == 0 && net.is_some() {
            self.production
                .as_ref()
                .map_or(0, |c| match c.workers[i].practice[0] {
                    0..=12 => 0,
                    13..=100 => 1,
                    _ => 2,
                })
        } else {
            0
        };
        if let Some(b) = self.book_mut() {
            if job == 0 && net.is_some() {
                b.shifts[gross as usize] += 1;
                b.wages += gross;
                b.by_skill[tier] += 1;
                b.skill_pay[tier] += gross;
                if !b.bakers.contains(&i) {
                    b.bakers.push(i);
                }
            }
            let d = &mut b.diaries[i];
            d.observe(t, job, site, net);
            if let Some(n) = net.filter(|_| b.deferred) {
                d.payday = (t / DAY + 1) * DAY;
                d.due += n;
            }
            if let Some(n) = net.filter(|_| job == 0) {
                d.note = format!("Baked for {gross} coins. Earned {n} after deductions.");
            }
            if b.deferred {
                self.people[i].coins -= net.unwrap_or_default();
            }
        }
    }
    pub(crate) fn consider(&self, i: Id, j: Id) -> Option<Comparison> {
        let b = self.living_book()?;
        let p = &self.people[i];
        let t = self.clock.now;
        let job = self.people[j].job;
        let d = &b.diaries[i];
        let (reported, at) = b.diaries[j].forecast(job, t, true)?;
        // Check how often the same interruption has previously ended in paid work.
        let mut resumed = 0;
        let mut idle = 0;
        for e in d
            .days
            .iter()
            .filter(|e| e.trade == p.job && recall(t - e.at, false) != Recall::Missing)
        {
            resumed += i64::from(e.recovered);
            idle += i64::from(e.failed.is_some() && e.shifts == 0);
        }
        let past = d.forecast(p.job, t, false).map_or(0, |v| v.0);
        let s = self.society.as_ref()?;
        let needs_extra = s.families[i] == House::Head
            && !s.provisions[i]
            && s.families.iter().any(|f| *f == House::Dependent(i));
        let reserve =
            i64::from(p.inventory[0]) + p.coins / self.price(0) >= 1 + i64::from(needs_extra);
        let urgent = !reserve && p.hunger >= 55;
        let bridge = i64::from(self.job_open() && self.can_labour_here(i));
        // Two days of earnings. Training consumes six hours of a twelve-hour work day.
        // Discount the mentor's experience for a beginner and for stale testimony.
        let novice = self.production.as_ref()?.workers[i].practice[job] < 12;
        let change = reported * 3 / 2 * if novice { 3 } else { 4 } / 4
            * if t - at > DAY { 1 } else { 2 }
            / 2;
        // A mentor describes their own receipts, without promising paid work.
        // Use the listener's trust. Seeing the same speaker twice adds no weight.
        let confidence = if b.discount {
            (100 + i64::from(p.trust(j).clamp(0, 100))) / 2
        } else {
            100
        };
        let tools = if b.discount
            && job == 1
            && !self.plane_right(i)
            && !self
                .production
                .as_ref()?
                .planes
                .iter()
                .any(|a| a.owner == i || a.partner == Some(i))
        {
            4
        } else {
            0
        };
        let change = change * confidence / 100 - tools;
        // If the current day is still incomplete, use the prior productive
        // day's estimate in proportion to observed recoveries.
        let previous = d
            .days
            .iter()
            .rev()
            .find(|e| e.trade == p.job && e.shifts > 0 && e.at / DAY < t / DAY)
            .map_or(0, |e| match recall(t - e.at, false) {
                Recall::Clear => e.net,
                Recall::Gist => 4,
                Recall::Missing => 0,
            });
        let stay = 2 * past.max(previous * resumed / (resumed + idle + 1)) + bridge;
        Some(Comparison {
            at: t,
            mentor: j,
            stay,
            change,
            urgent,
            took: !urgent && change > stay,
            reported_at: at,
            confidence,
            tools,
            bridge,
            trade: job,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bakery() -> World {
        let mut w = World::new(53, 50);
        w.inhabit("village");
        w.productive();
        w.livelihoods();
        w.boundary = Some(Box::default());
        w.place(1, 9);
        w.people[1].job = 0;
        w.people[1].employer = None;
        w.people[1].debt = 0;
        w.stock[0] = 0;
        w.treasury = 20;
        let s = w.society.as_mut().unwrap();
        s.flour_waiting = 5;
        s.wood_waiting = 5;
        w
    }
    #[test]
    fn recall_is_private_bounded_and_repeatable() {
        let mut d = Diary::default();
        for t in 0..6 {
            d.observe(t, 7, 7, None);
        }
        assert_eq!(d.days.len(), 1);
        assert_eq!(d.days[0].retries, 6);
        d.observe(60, 7, 7, Some(2));
        assert_eq!(d.recoveries, 1);
        assert_eq!(d.forecast(7, 60, false), Some((2, 60)));
        assert_eq!(d.forecast(7, 60 + 2 * DAY, false), Some((4, 60)));
        assert_eq!(d.forecast(7, 60 + 5 * DAY, false), None);
        assert_eq!(d.forecast(7, 60 + 5 * DAY, true), Some((4, 60)));
        assert_eq!(d.forecast(7, 60 + 7 * DAY, true), None);
        for day in 1..=9 {
            d.observe(day * DAY, 0, 9, None);
        }
        assert_eq!((d.days.len(), d.omitted), (8, 2));
        assert_eq!(d.forecast(7, 10 * DAY, true), None);
    }
    #[test]
    fn recalled_pay_loses_weight_before_details_fade() {
        let mut d = Diary::default();
        d.observe(DAY - 60, 0, 9, Some(10));
        d.observe(DAY, 0, 9, Some(2));
        assert_eq!(d.forecast(0, DAY, false).unwrap().0, 6);
        assert_eq!(d.forecast(0, DAY + 320, false).unwrap().0, 4);
        assert_eq!(d.days[0].net, 10);
    }
    #[test]
    fn a_sale_can_restart_a_full_bakery_without_creating_money() {
        let mut w = bakery();
        w.stock[0] = 500;
        let before = w.accounts();
        assert!(!w.work(1));
        assert_eq!(w.accounts(), before);
        w.place(2, 0);
        w.people[2].coins = 20;
        for _ in 0..5 {
            assert!(w.buy(2, 0));
        }
        let cash = w.accounts().0;
        assert!(w.work(1));
        assert_eq!(
            w.accounts().0,
            cash + w.boundary.as_ref().unwrap().receipts[0]
        );
        assert_eq!(w.living_book().unwrap().replenishment, 0);
        assert!(!w.work(1));
    }
    #[test]
    fn bids_are_funded_and_sensitive_to_skill_and_applicants() {
        let mut w = bakery();
        let b = w.book_mut().unwrap();
        assert_eq!(b.quote(0, 0, 50, 0), Some(1));
        b.today = 5;
        assert_eq!(b.quote(0, 0, 50, 0), Some(3));
        assert_eq!(b.quote(0, 100, 50, 0), Some(5));
        b.bakers = vec![2, 3];
        assert_eq!(b.quote(0, 100, 50, 0), Some(4));
        w.production.as_mut().unwrap().workers[1].practice[0] = 100;
        w.treasury = 3;
        let before = w.accounts();
        assert!(!w.work(1));
        assert_eq!(before, w.accounts());
        assert_eq!(w.society.as_ref().unwrap().wood_waiting, 5);
    }
    #[test]
    fn escrow_is_paid_once_after_reload() {
        let mut w = bakery();
        w.book_mut().unwrap().deferred = true;
        let coins = w.people[1].coins;
        assert!(w.work(1));
        assert_eq!(coins, w.people[1].coins);
        let due = w.living_book().unwrap().diaries[1].due;
        assert!(due > 0);
        let mut copy: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        for v in [&mut w, &mut copy] {
            let total = v.accounts();
            v.clock.now += DAY;
            v.collect_pay(1);
            v.collect_pay(1);
            assert_eq!(coins + due, v.people[1].coins);
            assert_eq!(total, v.accounts());
        }
        assert_eq!(
            serde_json::to_vec(&w).unwrap(),
            serde_json::to_vec(&copy).unwrap()
        );
    }
    #[test]
    fn hidden_renewal_cannot_change_a_local_report() {
        let mut w = bakery();
        w.place(1, 0);
        w.place(2, 0);
        w.people[2].job = 7;
        let t = w.clock.now;
        w.book_mut().unwrap().diaries[2].observe(t, 7, 7, Some(10));
        let before = w.consider(1, 2).unwrap();
        w.production
            .as_mut()
            .unwrap()
            .resources
            .get_mut("woodland")
            .unwrap()
            .daily = 0;
        for _ in 0..6 {
            let after = w.consider(1, 2).unwrap();
            assert_eq!(before.change, after.change);
            assert_eq!(after.reported_at, t);
        }
        w.people[1].inventory[0] = 0;
        w.people[1].coins = 0;
        w.people[1].hunger = 80;
        assert!(!w.consider(1, 2).unwrap().took);
    }
}
