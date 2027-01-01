//! Same fixed steps for the local renderer and unattended input replays.
use crate::observer::{available, interact, start};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use village::*;

// A wait costs exactly the same minute as the attempted action. Sample after
// settlement, so unrelated events during that minute don't appear on a receipt.
fn receipt(wait: &World, now: &World, verb: &str, id: usize, message: &str) -> Option<Value> {
    let a = &wait.people[0];
    let b = &now.people[0];
    let (text, detail) = match verb {
        "give" if a.coins == b.coins + 1 => {
            let old = &wait.people[id];
            let p = &now.people[id];
            let reply = if old.coins == 0 {
                "I had no coins left. Thank you."
            } else if p.trust(0) >= 70 {
                "I knew I could count on you."
            } else {
                "Thank you for the coin."
            };
            (
                format!(
                    "You gave {} one coin.  Your coins  {} → {}\n{}: “{}”",
                    p.name, a.coins, b.coins, p.name, reply
                ),
                format!(
                    "{}’s coins  {} → {}\nTrust in you  {} → {}",
                    p.name,
                    old.coins,
                    p.coins,
                    old.trust(0),
                    p.trust(0)
                ),
            )
        }
        "bread" if b.inventory[0] == a.inventory[0] + 1 => (
            format!(
                "You bought one loaf.  Coins  {} → {}    Loaves  {} → {}\nAt the stall  {} → {} loaves    Price per loaf  {} → {}",
                a.coins,
                b.coins,
                a.inventory[0],
                b.inventory[0],
                wait.stock[0],
                now.stock[0],
                wait.price(0),
                now.price(0)
            ),
            format!("Market treasury  {} → {}", wait.treasury, now.treasury),
        ),
        "latch" if wait.door_closed != now.door_closed => (
            message.into(),
            if now.door_closed {
                "Open → closed"
            } else {
                "Closed → open"
            }
            .into(),
        ),
        "take" | "put" | "bench" if wait.plane.location != now.plane.location => (
            format!(
                "{}. {} still owns the plane.",
                message, now.people[now.plane.owner].name
            ),
            format!("{:?} → {:?}", wait.plane.location, now.plane.location),
        ),
        _ => return None,
    };
    Some(json!({"at":now.clock.now,"verb":verb,"target":id,"text":text,"detail":detail}))
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Differences {
    seen: std::collections::BTreeSet<usize>,
    first: Option<Value>,
}
impl Differences {
    fn sample(&mut self, actual: &World, without: &World) {
        for i in 1..actual.people.len() {
            let a = &actual.people[i];
            let b = &without.people[i];
            if (a.site, a.destination, &a.activity, a.health, a.hunger)
                != (b.site, b.destination, &b.activity, b.health, b.hunger)
            {
                self.seen.insert(i);
                if self.first.is_none() {
                    let state = |w: &World| {
                        let p = &w.people[i];
                        json!({"activity":p.activity,"site":p.site,"destination":p.destination,
                               "health":p.health,"hunger":p.hunger,"coins":p.coins,"bread":p.inventory[0],"stock":w.stock[0],"price":w.price(0)})
                    };
                    self.first = Some(
                        json!({"at":actual.clock.now,"who":a.name,"with":state(actual),"without":state(without)}),
                    );
                }
            }
        }
    }
    fn report(&self, minutes: u64) -> Value {
        json!({"minutes":minutes,"count":self.seen.len(),"first":self.first})
    }
}
fn forecast(mut actual: World, mut without: World) -> Value {
    let mut diff = Differences::default();
    for _ in 0..DAY {
        actual.advance(1);
        actual.player_practice(false);
        without.advance(1);
        without.player_practice(false);
        diff.sample(&actual, &without);
    }
    diff.report(DAY)
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Journal {
    entries: std::collections::VecDeque<Value>,
    omitted: u64,
    shadow: Option<World>,
    diff: Differences,
}
impl Journal {
    fn tick(&mut self, actual: &World) {
        let Some(other) = self.shadow.as_mut() else {
            return;
        };
        other.advance(1);
        other.player_practice(false);
        self.diff.sample(actual, other);
        let entry = self.entries.front_mut().unwrap();
        let elapsed = actual.clock.now - entry["at"].as_u64().unwrap();
        entry["live"] = self.diff.report(elapsed);
        if elapsed >= DAY {
            self.shadow = None;
        }
    }
    fn append(&mut self, mut entry: Value, actual: &World, wait: World) {
        self.diff = Differences::default();
        entry["live"] = self.diff.report(0);
        entry["forecast"] = forecast(actual.clone(), wait.clone());
        self.shadow = Some(wait);
        self.entries.push_front(entry);
        if self.entries.len() > 12 {
            self.omitted += 1;
            self.entries.pop_back();
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Field {
    journal: Journal,
    w: World,
    frame: u64,
}
impl Field {
    fn new(seed: u64, case: &str) -> Self {
        let mut w = if matches!(case, "audit-threat" | "audit-witness" | "aftermath") {
            let mut w = World::playable(seed, true);
            w.advance(0);
            if case == "aftermath" {
                w.inhabit(case);
            }
            if case == "audit-threat" {
                assert!(w.threaten(0, 1));
            } else {
                assert!(w.damage(Some(0), 1, 100));
            }
            w
        } else if matches!(
            case,
            "control"
                | "free"
                | "town"
                | "town2"
                | "town4"
                | "town8"
                | "town60"
                | "town-rich"
                | "town-teaching"
                | "town-school"
                | "wages"
                | "skills"
                | "skills-fuel"
                | "orders"
                | "orders-fuel"
                | "firms"
                | "premium"
                | "fuel"
                | "productive"
                | "village"
                | "winter"
                | "public"
                | "hidden"
                | "false"
                | "quiet"
                | "few"
                | "none"
        ) {
            World::playable(seed, case != "free")
        } else {
            let mut w = start(seed, case);
            w.enable_field();
            w
        };
        w.advance(0);
        if matches!(
            case,
            "public" | "hidden" | "false" | "quiet" | "few" | "none"
        ) {
            w.shortage(case)
        } else {
            w.begin_survival("ordinary")
        };
        w.enable_justice();
        if matches!(
            case,
            "productive"
                | "wages"
                | "skills"
                | "skills-fuel"
                | "orders"
                | "orders-fuel"
                | "firms"
                | "premium"
                | "fuel"
        ) {
            w.inhabit("village");
            w.productive();
            if case != "productive" {
                w.boundary = Some(Box::default());
                w.livelihoods();
                if matches!(
                    case,
                    "skills" | "skills-fuel" | "orders" | "orders-fuel" | "firms" | "premium"
                ) {
                    w.enable_skills(Mode::Combined);
                }
                if matches!(case, "orders" | "orders-fuel" | "firms" | "premium") {
                    w.open_bakery();
                    if matches!(case, "firms" | "premium") {
                        w.start_firms(true, true);
                        if case == "premium" {
                            w.boundary.as_mut().unwrap().buyers[1] =
                                Some(Offer::new(None, 6, DAY, 0, None));
                        }
                    }
                }
                if matches!(
                    case,
                    "fuel" | "skills-fuel" | "orders-fuel" | "firms" | "premium"
                ) {
                    w.production
                        .as_mut()
                        .unwrap()
                        .resources
                        .get_mut("woodland")
                        .unwrap()
                        .daily = 5;
                }
            }
        } else if case.starts_with("town") {
            w.start_integrated_town(
                if matches!(case, "town-rich" | "town-teaching" | "town-school") {
                    6
                } else {
                    1
                },
            );
            if matches!(case, "town-teaching" | "town-school") {
                w.town.as_mut().unwrap().policy = town::Policy::combined();
            }
            let days = match case {
                "town2" => 2,
                "town4" => 4,
                "town8" | "town-rich" => 8,
                "town60" | "town-teaching" => 60,
                _ => 0,
            };
            w.advance(days * DAY);
        } else if case == "village" || case == "winter" {
            w.inhabit(case);
        }
        Self {
            w,
            frame: 0,
            journal: Journal::default(),
        }
    }
    fn step(&mut self, n: u64, axis: [f64; 2], run: bool) {
        for _ in 0..n {
            let old = self.w.body;
            self.w.steer(axis, run);
            if self.w.body != old {
                self.w.player_practice(true);
            }
            if let Some(shadow) = &mut self.journal.shadow {
                let before = shadow.body;
                shadow.steer(axis, run);
                if shadow.body != before {
                    shadow.player_practice(true);
                }
            }
            self.frame += 1;
            if self.frame % 300 == 0 {
                self.w.advance(1);
                self.w.player_practice(false);
                self.journal.tick(&self.w);
            }
        }
    }
    fn position(&self, i: usize) -> [f64; 2] {
        if i == 0 {
            return self.w.body.unwrap();
        }
        if self.w.people[i].destination.is_none() {
            return self.w.duty(i, (self.frame % 300) as f64 / 300.).0;
        }
        let path = self.w.waypoints(i);
        if path.len() > 1 {
            let due = self.w.clock.entries.iter().find(|e| e.2 == i).unwrap().0;
            let left = (due - self.w.clock.now) as f64 - (self.frame % 300) as f64 / 300.;
            for ab in path.windows(2) {
                let [x, z, t] = ab[0];
                let [u, v, end] = ab[1];
                if left >= end {
                    let f = ((t - left) / (t - end)).clamp(0., 1.);
                    return [x + (u - x) * f, z + (v - z) * f];
                }
            }
        }
        let [x, z, _] = *path.last().unwrap();
        [x, z]
    }
    fn action(&mut self, verb: &str, id: usize) -> String {
        if self.w.town.is_some()
            && !matches!(verb, "bread" | "talk" | "give" | "latch" | "" | "motion")
        {
            return "Unavailable in this town".into();
        }
        if self.w.society.is_none()
            || !matches!(
                verb,
                "sponsor"
                    | "donate"
                    | "haul"
                    | "lend"
                    | "credit"
                    | "permission"
                    | "testify"
                    | "hall"
                    | "talk"
            )
        {
            return self.act(verb, id);
        }
        let before = self.w.clone();
        let msg = self.act(verb, id);
        if self.w.serial != before.serial {
            let text = if id > 0 && id < 50 {
                format!("{} · {msg}", self.w.people[id].name)
            } else {
                msg.clone()
            };
            let entry = json!({"at":self.w.clock.now,"text":text,"detail":self.w.local_news(),"verb":verb,"target":id});
            self.journal.append(entry, &self.w, before);
        }
        msg
    }
    fn act(&mut self, verb: &str, id: usize) -> String {
        if verb == "board" && self.w.bakery().is_some() && self.w.people[0].site == 0 {
            return self.w.board();
        }
        if verb == "practice" {
            return if self.w.local_craft() == Some(id) && self.w.start_player_shift(id) {
                format!(
                    "{} · Walk to cancel.",
                    self.w.skills().unwrap().students[0].note
                )
            } else {
                if self.w.bakery().is_some() {
                    "No agreement. Check your location, available inputs and pay.".into()
                } else {
                    "No practice available here.".into()
                }
            };
        }
        if verb == "sponsor" {
            return if self.w.sponsor(id) {
                format!(
                    "Paid 4 coins for a plane for {}. It lasts 24 shifts.",
                    self.w.people[id].name
                )
            } else {
                "Cannot commission the plane here.".into()
            };
        }
        if verb == "testify" {
            return if self.w.testify() {
                "Statement filed"
            } else {
                "No eligible eyewitness account"
            }
            .into();
        }
        if verb == "hall" {
            return self.w.hall_visit();
        }
        if verb == "donate" {
            return if self.w.donate(0) {
                "One loaf added to the village store"
            } else {
                "Cannot donate here"
            }
            .into();
        }
        if verb == "haul" {
            return if self.w.haul() {
                "Delivered supplies for one coin"
            } else {
                "No delivery available"
            }
            .into();
        }
        if verb == "permission" && self.w.society.is_some() && id == self.w.plane.owner {
            return if self.w.permission(0) {
                "Permission granted for six hours"
            } else {
                "Permission unavailable"
            }
            .into();
        }
        if matches!(verb, "lend" | "credit")
            && id > 0
            && id < 50
            && self.w.within(self.position(id), 2.)
        {
            return if self.w.offer_loan(0, id, verb == "lend") {
                "Loan accepted. Due tomorrow."
            } else {
                "No agreement. Nothing changed."
            }
            .into();
        }
        if verb == "talk"
            && self.w.society.is_some()
            && id > 0
            && id < 50
            && self.w.local(0, id)
            && self.w.within(self.position(id), 2.)
        {
            let p = &self.w.people[id];
            if let Some(a) = &self.w.town {
                let m = &a.minds[id];
                if let Some(e) = m.contract {
                    return format!(
                        "I agreed to work at {} for {} coins per batch. {}",
                        if e.site == 1 {
                            "the Market Street building"
                        } else {
                            &self.w.places[e.site]
                        },
                        e.wage,
                        m.outcome
                    );
                }
                if let Some(e) = m
                    .notice
                    .filter(|e| e.open && e.confidence(self.w.clock.now) > 0)
                {
                    return format!(
                        "I heard about a job paying {} coins per batch. It may be filled by now.",
                        e.wage
                    );
                }
                return if m.outcome.is_empty() {
                    "I haven't heard of an opening lately.".to_owned()
                } else {
                    m.outcome.clone()
                };
            }
            let mut answer = self.w.conversation(id);
            if let Some(c) = &self.w.production {
                if p.job == 1 {
                    let state = c
                        .planes
                        .iter()
                        .find(|t| t.owner == id || t.partner == Some(id))
                        .map_or_else(
                            || "I use the workshop plane.".to_string(),
                            |t| format!("My extra plane has {} shifts left.", t.remaining),
                        );
                    answer = format!(
                        "{state} I’ve missed {} attempts at work. {answer}",
                        c.workers[id].missed
                    );
                }
            }
            if let Some(boss) = p.employer {
                answer = answer.replace(
                    "I have an employer.",
                    &format!("I work for {}.", self.w.people[boss].name),
                );
            }
            if let Some(memory) = p.beliefs.iter().max_by_key(|m| m.confidence) {
                if memory.confidence >= 60 {
                    answer +=
                        &format!("\nI heard that {} died.", self.w.people[memory.victim].name);
                }
            }
            return answer;
        }
        if verb == "give" && (id >= 50 || !self.w.within(self.position(id), 2.)) {
            return "Out of reach".into();
        }
        if !available(&self.w, verb, id) {
            return "That action is no longer available".into();
        }
        let mut wait = self.w.clone();
        wait.advance(1);
        if verb == "give" && !wait.within(wait.duty(id, (self.frame % 300) as f64 / 300.).0, 2.) {
            self.w = wait;
            self.journal.tick(&self.w);
            return "They moved out of reach before you could give the coin".into();
        }
        let msg = interact(&mut self.w, verb, id).unwrap_or_else(|e| e);
        self.journal.tick(&wait);
        if let Some(entry) = receipt(&wait, &self.w, verb, id, msg) {
            let text = entry["text"].as_str().unwrap().to_owned();
            self.journal.append(entry, &self.w, wait);
            return text;
        }
        msg.into()
    }
    fn work_report(&self, i: usize) -> String {
        if let Some(a) = &self.w.town {
            let m = &a.minds[i];
            let t = self.w.clock.now;
            let basis = m
                .contract
                .or(m.notice)
                .map_or("No current lead".to_owned(), |e| {
                    format!(
                        "{:?} · {} minutes ago · confidence {}% · {}",
                        e.source,
                        t.saturating_sub(e.at),
                        e.confidence(t),
                        if e.open { "opening" } else { "turned away" }
                    )
                });
            let intent = match m.last {
                Some(town::mind::Plan::Attend(e)) => {
                    format!("Go to site {} for {} coins per batch", e.site, e.wage)
                }
                other => format!("{:?}", other.unwrap_or(town::mind::Plan::Home)),
            };
            let jobs = self.w.planning.plans.get(&i).map_or(0, |p| p.labour);
            let help = &self.w.society.as_ref().unwrap().notes[i];
            let training = if a.policy.apprentices {
                let levels = &self.w.production.as_ref().unwrap().workers[i].practice;
                let teacher = m.mentor.map_or(String::new(), |j| {
                    format!(" · Last teacher {}", self.w.people[j].name)
                });
                format!(
                    "\nBaking {} · Carpentry {} · {} lessons{teacher}",
                    levels[0], levels[1], m.lessons
                )
            } else {
                String::new()
            };
            return format!(
                "{basis}\nIntent · {intent}\nLast work result · {}\n{} batches · {} coins · {} refusals · {jobs} market jobs (lifetime){training}\n{help}",
                m.outcome, m.shifts, m.wages, m.refused
            );
        }
        let note = self.w.society.as_ref().map_or("", |s| s.notes[i].as_str());
        let Some(book) = self.w.living_book() else {
            return note.to_owned();
        };
        let d = &book.diaries[i];
        format!(
            "{}\n{} coins earned from primary shifts. {} returns to paid work.\n{}",
            d.note,
            d.paid,
            d.recoveries,
            self.w.skills().map_or_else(
                || note.to_owned(),
                |s| format!("{}\n{note}", s.students[i].note)
            )
        )
    }
    fn view(&self, message: String, motion: bool) -> Value {
        let w = &self.w;
        let p = &w.people[0];
        let mut actions = vec![];
        if let Some(g) = w.local_craft() {
            actions.push(json!(["practice", g, format!("Try {} work", JOBS[g])]));
        }
        if w.society.is_some() && p.site == 10 {
            actions.push(json!(["testify", 0, "Give eyewitness testimony"]));
            actions.push(json!(["hall", 0, "Ask the reeve about orders"]));
        }
        if w.society.is_some() && p.site == 0 {
            if w.bakery().is_some() {
                actions.push(json!(["board", 0, "Read local work notices"]));
            }
            actions.push(json!(["haul", 0, "Deliver bakery supplies for pay"]));
            if p.inventory[0] > 0 {
                actions.push(json!(["donate", 0, "Donate a loaf to the store"]));
            }
        }
        let mut offer = |verb: &str, id: usize, label: String| {
            if available(w, verb, id) {
                actions.push(json!([verb, id, label]));
            }
        };
        // Resolve a path once for both interaction range and animation.
        let poses: Vec<_> = w
            .people
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let (base, activity) = w.duty(i, (self.frame % 300) as f64 / 300.);
                let position = if i == 0 || a.destination.is_some() {
                    self.position(i)
                } else {
                    base
                };
                (position, activity)
            })
            .collect();
        for (i, &(position, _)) in poses.iter().enumerate().skip(1) {
            if !w.within(position, 2.) {
                continue;
            }
            offer(
                "sponsor",
                i,
                format!("Buy {} a plane · 4 coins", w.people[i].name),
            );
            offer("give", i, format!("Give {} one coin", w.people[i].name));
            offer("talk", i, format!("Talk to {}", w.people[i].name));
            if i == w.plane.owner {
                offer("permission", i, "Ask to borrow the plane".into());
            }
            offer("lend", i, format!("Offer {} a tool loan", w.people[i].name));
            offer(
                "credit",
                i,
                format!("Offer {} one coin on credit", w.people[i].name),
            );
        }
        offer(
            "latch",
            w.door_closed as usize,
            if w.door_closed {
                "Open workshop door"
            } else {
                "Close workshop door"
            }
            .into(),
        );
        offer(
            "bread",
            w.price(0) as usize,
            format!("Buy bread · {} coin(s)", w.price(0)),
        );
        offer(
            "take",
            match w.plane.location {
                Location::Floor { station, .. } => station + 1,
                _ => 0,
            },
            "Pick up plane".into(),
        );
        offer("bench", 0, "Return plane to bench".into());
        offer("put", 0, "Set plane down".into());
        if w.town.is_some() {
            actions.retain(|a| matches!(a[0].as_str(), Some("bread" | "talk" | "give" | "latch")));
            for a in &mut actions {
                if a[0] == "latch" {
                    a[2] = json!("Use building door")
                }
            }
        }
        let cast: Vec<_> = w
            .people
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let ([x, z], activity) = poses[i];
                let mut row = json!([
                    a.name,
                    x,
                    z,
                    activity,
                    a.health,
                    JOBS[a.job],
                    a.destination.is_some()
                ]);
                if motion {
                    return row;
                }
                row.as_array_mut().unwrap().extend([
                    json!(w.intents.get(&i)),
                    json!(a.hunger),
                    json!(a.fatigue),
                    Value::String(format!(
                        "{}\n{}\n{}",
                        w.food_report(i),
                        w.justice_report(i),
                        self.work_report(i)
                    )),
                ]);
                row
            })
            .collect();
        let mut frame = json!({"cast":cast,"seconds":w.clock.now*60+self.frame%300/5,"place":w.room(0),"closed":w.door_closed,"coins":p.coins,"bread":p.inventory[0],"actions":actions,"message":message,"plane":w.plane.location,"floor":w.floor_anchor(),"seed":w.seed.to_string()});
        if let Some(a) = &w.town {
            let look = a.visual(w.clock.now, 1);
            frame["property"] = json!(look);
            if p.site == 1 {
                frame["place"] = json!(format!("Market street · {look}"));
            }
            if !motion {
                let mut text = String::new();
                for lot in &a.properties {
                    if let Some(f) = &lot.company {
                        let q = f.statement(7);
                        text.push_str(&format!("{} · {} · {} of {} positions\n{} coins · 7d profit {} · cash flow {}\n",a.visual(w.clock.now,lot.site),w.people[f.manager].name,f.staff.len(),a.catalog.sizes[lot.size].positions,f.cash,q.profit(),q.flow()));
                    } else {
                        text.push_str("Vacant property\n")
                    }
                }
                if let Some(line) = a.log.back() {
                    text.push_str(line);
                }
                frame["bakery"] = json!(text);
            }
        }
        if let Some(s) = w.skills() {
            frame["practice"] = json!(w.practice_remaining().map_or_else(
                || s.students[0].note.clone(),
                |m| format!("Practising · {m} village minutes left · Walk to cancel")
            ));
        }
        if !motion {
            if let Some(b) = w.bakery() {
                frame["bakery"] = json!(format!(
                    "Bakery accounts · {} coins left\nOpening {} + sales {} − supplies {} − pay {}\n{} shifts agreed · {} beginner shifts · {} counteroffers raised pay\n{} teaching coins across all trades · {} coins shared within families",
                    b.till,
                    b.capital,
                    b.sales,
                    b.inputs,
                    b.payroll,
                    b.signed,
                    b.beginner,
                    b.raises,
                    b.fees,
                    b.support
                ));
            }
            if w.enterprise(1).is_some() {
                frame["bakery"]=json!([0,1].map(|g|{
 let f=w.enterprise(g).unwrap();
 let o=f.office.as_ref().unwrap();
 let manager=o.manager.map_or("vacant",|i|w.people[i].name.as_str());
 format!("{} · {:?} · {} · wood bid {}\n{} start + {} sales − {} inputs − {} pay = {} coins",["Bakery","Workshop"][g],o.status,manager,w.timber_offer(g),f.capital,f.sales,f.inputs,f.payroll,f.till)
 }).join("\n"));
            }
            frame["news"] = json!(w.local_news());
            frame["journal"] = json!(self.journal.entries);
            frame["omitted"] = json!(self.journal.omitted);
            frame["tracking"] = json!(self.journal.shadow.is_some());
            frame["events"] = json!(w.events.iter().rev().take(10).collect::<Vec<_>>());
        }
        frame
    }
}
fn slot() -> Result<std::path::PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("No home directory")?;
    Ok(std::path::PathBuf::from(home)
        .join(".living-village")
        .join("m61.json"))
}
impl Field {
    fn save(&self) -> Result<(), String> {
        let path = slot()?;
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, bytes)
            .and_then(|_| std::fs::rename(temp, path))
            .map_err(|e| e.to_string())
    }
    fn load() -> Result<Self, String> {
        let bytes = std::fs::read(slot()?).map_err(|_| "No saved M61 game")?;
        Self::decode(&bytes)
    }
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        let state: Self = serde_json::from_slice(bytes).map_err(|_| "Unreadable save")?;
        if state.w.people.len() != 50 || state.w.body.is_none() {
            return Err("Incompatible save".into());
        }
        Ok(state)
    }
}

// The client keeps only the last complete snapshot in RAM. An interrupted
// action is never submitted twice, and recovery never touches the F5 save.
pub fn run(seed: u64, case: &str, checkpoints: bool) {
    let mut next_snapshot = 0;
    let mut first = true;
    let mut game = Field::new(seed, case);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line == "quit" {
            break;
        }
        if first && checkpoints && line.starts_with('@') {
            let Ok(saved) = Field::decode(line[1..].as_bytes()) else {
                return;
            };
            game = saved;
            first = false;
            continue;
        }
        first = false;
        let mut motion = false;
        let message = match serde_json::from_str::<(u64, f64, f64, bool, String, usize)>(&line) {
            Ok((0, _, _, _, verb, _)) if verb == "save" => {
                game.save().map_or_else(|e| e, |_| "Game saved".into())
            }
            Ok((0, _, _, _, verb, _)) if verb == "load" => match Field::load() {
                Ok(saved) => {
                    game = saved;
                    "Game restored".into()
                }
                Err(e) => e,
            },
            Ok((0, _, _, _, verb, id @ (7 | 44 | 48))) if verb == "restart" => {
                game = Field::new(id as u64, "control");
                String::new()
            }
            Ok((0, _, _, _, verb, 7))
                if matches!(
                    verb.as_str(),
                    "public" | "hidden" | "false" | "quiet" | "few" | "none"
                ) =>
            {
                game = Field::new(7, &verb);
                "The bread stall is empty. Open F3 to inspect food beliefs.".into()
            }
            Ok((0, _, _, _, verb, 3))
                if matches!(verb.as_str(), "town-teaching" | "town-school") =>
            {
                game = Field::new(3, &verb);
                "Village 3 · paid lessons · six coins per board".into()
            }
            Ok((0, _, _, _, verb, id @ (7 | 9 | 25 | 34 | 44 | 53 | 68 | 75)))
                if matches!(
                    verb.as_str(),
                    "wages"
                        | "skills"
                        | "skills-fuel"
                        | "orders"
                        | "orders-fuel"
                        | "firms"
                        | "premium"
                        | "town"
                        | "town2"
                        | "town4"
                        | "town8"
                        | "town60"
                        | "town-rich"
                        | "town-teaching"
                        | "town-school"
                        | "fuel"
                        | "productive"
                        | "village"
                        | "aftermath"
                        | "winter"
                ) =>
            {
                game = Field::new(id as u64, &verb);
                "A new village day begins".into()
            }
            Ok((0, _, _, _, verb, 44)) if verb == "restart-witness" => {
                game = Field::new(44, "audit-witness");
                "You killed Thomas in the workshop. William saw the attack.\nPress F3 and select William to inspect his response.".into()
            }
            Ok((n, x, z, run, verb, id)) if n <= 3600 => {
                game.step(n, [x, z], run);
                motion = verb == "motion";
                if motion || verb.is_empty() {
                    String::new()
                } else {
                    game.action(&verb, id)
                }
            }
            _ => "Invalid input".into(),
        };
        game.w.check();
        let mut view = game.view(message, motion);
        if checkpoints && (!motion || game.frame >= next_snapshot) {
            view["checkpoint"] = Value::String(serde_json::to_string(&game).unwrap());
            next_snapshot = game.frame + 600;
        }
        let data = serde_json::to_vec(&view).unwrap();
        if out
            .write_all(&(data.len() as u32).to_le_bytes())
            .and_then(|_| out.write_all(&data))
            .and_then(|_| out.flush())
            .is_err()
        {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walking_and_running_use_metres() {
        let mut a = Field::new(7, "control");
        let mut b = Field::new(7, "control");
        for g in [&mut a, &mut b] {
            g.w.body = Some([0., 0.]);
            g.w.place(0, 0);
        }
        a.step(60, [1., 0.], false);
        assert!((a.position(0)[0] - 1.4).abs() < 1e-6);
        b.step(60, [1., 0.], true);
        assert!((b.position(0)[0] - 3.2).abs() < 1e-6);
    }
    #[test]
    fn partition_and_chunking() {
        let mut a = Field::new(7, "control");
        let mut b = Field::new(7, "control");
        for g in [&mut a, &mut b] {
            g.w.door_closed = true;
        }
        a.step(300, [-1., 0.], true);
        for _ in 0..10 {
            b.step(30, [-1., 0.], true)
        }
        assert_eq!(a.w.hash(), b.w.hash());
        assert!(a.position(0)[0] > -9.75);
        assert!(!a.w.local(0, 2));
        assert_eq!(a.w.clock.now, 180 * DAY + 601);
    }
}

#[cfg(test)]
mod journal_tests {
    use super::*;
    #[test]
    fn gift_is_a_transfer_even_when_routines_stay_the_same() {
        let mut g = Field::new(7, "control");
        g.action("give", 42);
        assert!(g.journal.entries.is_empty());
        let mut expected = g.w.clone();
        interact(&mut expected, "give", 1).unwrap();
        g.action("give", 1);
        assert_eq!(expected.hash(), g.w.hash());
        let entry = &g.journal.entries[0];
        assert!(entry["detail"].as_str().unwrap().contains("40 → 50"));
        assert_eq!(entry["forecast"]["count"], 0);
        g.step(300, [0., 0.], false);
        g.action("give", 1);
        assert_eq!(g.journal.entries[1]["live"]["minutes"], 2);
        assert_eq!(g.journal.entries[0]["live"]["minutes"], 0);
    }
    #[test]
    fn waiting_reproduces_purchase_forecast() {
        let mut g = Field::new(48, "control");
        for (n, d) in [(30, [0., 1.]), (150, [1., 0.]), (130, [0., -1.])] {
            g.step(n, d, false);
        }
        let price = g.w.price(0);
        let count = g.w.people[0].inventory[0];
        g.action("bread", price as usize);
        assert_eq!(g.w.people[0].inventory[0], count + 1);
        g.step(DAY * 300, [0., 0.], false);
        let r = &g.journal.entries[0];
        assert_eq!(r["forecast"], r["live"]);
        assert!(g.journal.shadow.is_none());
    }
}

#[test]
fn save_mid_loan_preserves_journal_and_future() {
    let mut a = Field::new(7, "village");
    let mut control = a.w.clone();
    assert!(a.action("lend", 1).contains("accepted"));
    assert_eq!(
        a.w.people[0].inventory[9] + 1,
        control.people[0].inventory[9]
    );
    a.step(127, [0., 0.], false);
    let mut b: Field = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
    for f in [&mut a, &mut b] {
        f.step(3001, [0., 1.], false);
        f.w.advance(DAY);
        f.w.check();
    }
    control.advance(DAY + 10);
    assert_eq!(a.w.hash(), b.w.hash());
    assert_eq!(a.journal.entries, b.journal.entries);
    assert_ne!(a.w.hash(), control.hash());
}

#[test]
fn productive_gift_is_local_and_once() {
    let mut g = Field::new(53, "productive");
    g.w.body = Some(g.position(1));
    let old = g.w.people[0].coins;
    assert!(
        g.view(String::new(), false)["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a[0] == "sponsor" && a[1] == 1)
    );
    g.action("sponsor", 1);
    g.action("sponsor", 1);
    assert_eq!(g.w.people[0].coins, old - 4);
    assert_eq!(g.journal.entries.len(), 1);
    assert_eq!(g.w.production.as_ref().unwrap().planes.len(), 1);
    g.w.place(0, 0);
    assert!(!g.w.sponsor(2));
}

#[test]
fn motion_matches_inspector() {
    let mut f = Field::new(53, "wages");
    f.step(310, [1., 0.], false);
    let mut full = f.view(String::new(), false);
    let light = f.view(String::new(), true);
    for key in ["journal", "tracking", "omitted", "news", "events"] {
        full.as_object_mut().unwrap().remove(key);
    }
    for a in full["cast"].as_array_mut().unwrap() {
        a.as_array_mut().unwrap().truncate(7);
    }
    assert_eq!(full, light);
}

#[test]
fn practice_in_the_bakery_is_interactive() {
    let mut game = Field::new(7, "skills-fuel");
    game.w.place(0, 9);
    game.w.body = Some([-6., 16.]);
    assert_eq!(game.w.local_craft(), Some(0));
    assert!(game.action("practice", 0).contains("Walk to cancel"));
    assert!(
        game.view("".into(), true)["practice"]
            .as_str()
            .unwrap()
            .contains("minutes")
    );
    game.step(30, [0., 1.], false);
    assert_eq!(game.w.practice_remaining(), None);
    assert_eq!(game.w.skills().unwrap().attempts[0], 0);
}
