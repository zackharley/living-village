//! One private session per Godot process. No listening socket or shared save files.
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use village::*;

pub(crate) fn start(seed: u64, case: &str) -> World {
    let mut w = World::new(seed, 50);
    w.advance(180 * DAY + 600);
    if MARKET_CASES.contains(&case) {
        w.stage_market(case)
    } else if matches!(case, "missing" | "lost" | "lender") {
        w.stage_missing_tool(case)
    } else if case == "shut" {
        w.stage_shut_workshop();
        w.damage(Some(0), 1, 100);
    } else if case != "free" {
        w.scenario(case)
    }
    w
}
// A player selects a particular person, tool position, door state or quoted price.
// Recheck the same offer after the approach, before applying the world transition.
pub(crate) fn available(w: &World, verb: &str, target: usize) -> bool {
    let p = &w.people[0];
    if p.health <= 0 || p.destination.is_some() {
        return false;
    }
    if w.body.is_some() {
        use village::space::*;
        let point = match verb {
            "bread" => Some(STALL),
            "bench" => Some(BENCH),
            "take" => Some(w.floor_anchor().unwrap_or(BENCH)),
            "latch" => Some(LATCH),
            _ => None,
        };
        if let Some(mut pos) = point {
            if verb == "latch" {
                pos[0] += if w.body.unwrap()[0] < pos[0] {
                    -0.01
                } else {
                    0.01
                };
            }
            if !w.within(pos, 1.9) {
                return false;
            }
        }
    }
    match verb {
        "permission" | "talk" | "lend" | "credit" => {
            w.society.is_some() && target > 0 && target < w.people.len() && w.local(0, target)
        }
        "sponsor" => w.can_sponsor(target),
        "give" => target > 0 && target < w.people.len() && w.local(0, target) && p.coins > 0,
        "bread" => {
            p.site == 0 && w.stock[0] > 0 && w.price(0) as usize == target && p.coins >= w.price(0)
        }
        "latch" => p.site == 1 && target == usize::from(w.door_closed),
        "take" => {
            w.can_take_plane(0)
                && match w.plane.location {
                    Location::Bench => target == 0,
                    Location::Floor { station, .. } => target == station + 1,
                    _ => false,
                }
        }
        "put" => w.can_set_plane(0),
        "bench" => w.can_return_plane(0),
        _ => false,
    }
}

pub(crate) fn interact(
    w: &mut World,
    verb: &str,
    target: usize,
) -> Result<&'static str, &'static str> {
    if !available(w, verb, target) {
        return Err("That action is no longer available");
    }
    w.advance(1);
    if !available(w, verb, target) {
        return Ok(match verb {
            "give" => "They left before you could give the coin",
            "bread" => "The offer changed. Check the stall again",
            _ => "The tool is no longer available here",
        });
    }
    Ok(match verb {
        "give" if w.transfer(0, target, false) => "Gave one coin",
        "bread" if w.buy(0, 0) => "Bought one loaf",
        "latch" if w.toggle_door() => {
            if w.door_closed {
                "Closed the workshop door"
            } else {
                "Opened the workshop door"
            }
        }
        "latch" => "The passage is in use. Try again later",
        "take" if w.pick_plane(0) => {
            if w.plane_right(0) {
                "Picked up the plane"
            } else {
                "Took the plane without permission"
            }
        }
        "put" if w.set_plane(0, false) => "Set the plane down",
        "bench" if w.set_plane(0, true) => "Returned the plane to the bench",
        _ => "Could not complete the action",
    })
}

// Integer units of 1/60 village second. The NPC calendar remains minute based.
const MINUTE: u64 = 3600;
struct Session {
    phase: u64,
    world: World,
    arrival: Option<u64>,
    saves: [Option<(World, u64)>; 6],
    undo: std::collections::VecDeque<(World, u64)>,
}
impl Session {
    // Keep the beginning of each run and periodic points on long runs.
    fn command(
        &mut self,
        id: usize,
        cmd: &str,
        arg: Option<u64>,
        case: &str,
    ) -> Result<&'static str, &'static str> {
        if self.arrival.is_some() && !matches!(cmd, "view" | "tick" | "pulse") {
            return Err("Finish the walk first");
        }
        if cmd == "back" {
            (self.world, self.phase) = self.undo.pop_back().ok_or("No earlier point")?;
            return Ok("Earlier state restored");
        }
        let checkpoint = self.arrival.is_none()
            && match cmd {
                "new" | "load" | "save" | "view" => false,
                "tick" | "pulse" => self
                    .undo
                    .back()
                    .is_none_or(|(old, _)| self.world.clock.now >= old.clock.now + 15),
                _ => true,
            };
        let before = checkpoint.then(|| (self.world.clone(), self.phase));
        let result = self.apply(id, cmd, arg, case)?;
        // Resolve immediate reactions before rendering the paused minute.
        self.world.advance(0);
        if matches!(cmd, "new" | "load") {
            self.undo.clear()
        }
        if let Some(snapshot) = before {
            if self.undo.len() == 12 {
                self.undo.pop_front();
            }
            self.undo.push_back(snapshot);
        }
        Ok(result)
    }
    fn advance_clock(&mut self, units: u64) {
        let total = self.phase + units;
        let minutes = total / MINUTE;
        if minutes > 0 {
            self.world.advance(minutes);
        }
        self.phase = total % MINUTE;
    }
    fn elapse(&mut self, units: u64) -> &'static str {
        if let Some(left) = self.arrival {
            if units >= left {
                self.advance_clock(left);
                let to = self.world.people[0].destination.expect("active journey");
                self.world.place(0, to);
                self.world.people[0].activity = "present".into();
                self.arrival = None;
                self.advance_clock(units - left);
                return "Arrived";
            }
            self.arrival = Some(left - units);
        }
        self.advance_clock(units);
        ""
    }
    fn apply(
        &mut self,
        id: usize,
        cmd: &str,
        arg: Option<u64>,
        case: &str,
    ) -> Result<&'static str, &'static str> {
        let w = &mut self.world;
        let n = arg.unwrap_or(u64::MAX);
        match cmd {
            "view" => return Ok(""),
            "new"
                if arg.is_some()
                    && (matches!(case, "free" | "shut" | "missing" | "lost" | "lender")
                        || MARKET_CASES.contains(&case)
                        || STUDY.contains(&case)) =>
            {
                *w = start(n, case);
                self.phase = 0;
                return Ok("Village ready");
            }
            "save" if n < 6 => {
                self.saves[n as usize] = Some((w.clone(), self.phase));
                return Ok("Snapshot saved for this session");
            }
            "load" if n < 6 => {
                (*w, self.phase) = self.saves[n as usize].clone().ok_or("Empty snapshot")?;
                return Ok("Snapshot restored");
            }
            "pulse" if (1..=MINUTE * 43200).contains(&n) => return Ok(self.elapse(n)),
            "step" | "tick" if (1..=43200).contains(&n) => {
                // Legacy tick stops at arrival. Live pulses also apply any time
                // after arrival so frame boundaries cannot change the outcome.
                let delta = self.arrival.map_or(n * MINUTE, |left| left.min(n * MINUTE));
                return Ok(self.elapse(delta));
            }
            "door" => {
                if !w.toggle_door() {
                    return Err("Stockroom route in use • wait until arrival");
                }
                return Ok(if w.door_closed {
                    "Door shut • use the yard"
                } else {
                    "Workshop passage open"
                });
            }
            "pickup" if w.pick_plane(id) => return Ok("Picked up the plane"),
            "drop" if w.set_plane(id, false) => return Ok("Set the plane down"),
            "return" if w.set_plane(id, true) => return Ok("Returned the plane to the bench"),
            "pickup" | "drop" | "return" => return Err("Plane unavailable or out of reach"),
            "shortage" => {
                if w.stock[0] == 0 {
                    return Err("Market already out of bread");
                }
                let lost = w.stock[0];
                w.stock[0] = 0;
                w.record(0, None, &format!("market lost {lost} bread"), &[]);
                w.events.back_mut().unwrap().site = 0;
                return Ok("Market bread lost • private stores remain");
            }
            "interact" if id == 0 && arg.is_some() => return interact(w, case, n as usize),
            "walk" => {
                if id != 0
                    || n >= w.places.len() as u64
                    || n as usize == w.people[0].site
                    || w.people[0].destination.is_some()
                    || w.people[0].health <= 0
                {
                    return Err("Choose another destination");
                }
                let minutes = w.travel(0, n as usize);
                self.arrival = Some(minutes * MINUTE);
                return Ok("Walking");
            }
            "go" => {
                let site = w.people[id].site;
                if w.people[id].destination.is_some() {
                    return Err("Wait for arrival before visiting");
                }
                if site == w.people[0].site {
                    return Err("Already at this site");
                }
                w.player(&format!("go {site}"));
                return Ok("Player travelled • time advanced");
            }
            _ => {}
        }
        if id == 0 || !w.local(0, id) {
            return Err("Choose a living villager at the player’s site");
        }
        match cmd {
            "gift" if w.transfer(0, id, false) => Ok("One coin given"),
            "injure" if w.damage(Some(0), id, 25) => Ok("25 damage dealt"),
            "kill" if w.damage(Some(0), id, 100) => Ok("Fatal attack"),
            "rumour" if w.tell(0, id, Some(3)) => Ok("Shared an accusation against Margaret"),
            "rumour" => Err("Needs player evidence and listener trust"),
            "gift" => Err("Player has no coins"),
            _ => Err("Action unavailable"),
        }
    }
    fn view(&self, id: usize, result: Result<&str, &str>) -> Value {
        let w = &self.world;
        let mut due = [0; 50];
        for &(time, _, i) in &w.clock.entries {
            due[i] = time - w.clock.now
        }
        if let Some(due_at) = self.arrival {
            due[0] = due_at.div_ceil(MINUTE);
        }
        let nearby: Vec<_> = (1..w.people.len()).filter(|&i| w.local(0, i)).collect();
        let routes: Vec<_> = if id == 0 && self.arrival.is_none() {
            (0..w.places.len())
                .map(|to| {
                    let path = w.path_to(0, Some(to));
                    (*path.last().unwrap(), path[0][2])
                })
                .map(|(point, minutes)| [point[0], point[1], minutes])
                .collect()
        } else {
            vec![]
        };
        let cast: Vec<_> = w
            .people
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let visible = p.health > 0
                    || w.bodies
                        .iter()
                        .any(|b| b.victim == i && !b.cleared && !b.hidden);
                json!([
                    p.name,
                    p.site,
                    p.destination,
                    due[i],
                    p.health,
                    visible,
                    p.activity,
                    w.waypoints(i)
                ])
            })
            .collect();
        let slots: Vec<_> = self
            .saves
            .iter()
            .map(|s| s.as_ref().map(|(b, _)| (b.seed.to_string(), b.clock.now)))
            .collect();
        let p = &w.people[id];
        let events = w.events.iter().rev().take(16).collect::<Vec<_>>();
        let personal = w
            .events
            .iter()
            .rev()
            .filter(|e| e.actor == id || e.target == Some(id))
            .take(12)
            .collect::<Vec<_>>();
        let home = if p.site == 1 && p.destination.is_none() && p.health > 0 {
            Some(w.path_to(id, Some(p.home)))
        } else {
            None
        };
        let mut view = json!({"routes":routes,"nearby":nearby,"tools":w.stock[9],"tool_output":w.output[9],"tool_price":w.price(9),"job_open":w.job_open(),"last_job":w.planning.market.last_job,"advance":w.planning.market.advances.get(&id),"wear":w.planning.market.wear.get(&id),"hammer_life":HAMMER_LIFE,"recovery":w.planning.plans.get(&id),"kit_user":w.planning.kit_user,"sighting":w.planning.sightings.get(&id),"plane":w.plane,"floor":w.floor_anchor(),
        "handling":[w.can_take_plane(id),w.can_set_plane(id),w.can_return_plane(id)],
        "boards":w.output[1],"home_path":home,"room":w.room(id),"closed":w.door_closed,"undo":self.undo.len(),"ok":result.is_ok(),"message":result.unwrap_or_else(|msg|msg),"seed":w.seed.to_string(),
 "time":w.clock.now,"cast":cast,"roads":w.roads,"places":w.places,"person":p,"job":JOBS[p.job],
 "situation":w.situations.get(&id),"slots":slots,"events":events,"history":personal,"serial":w.serial,
 "dropped":w.serial-w.events.len() as u64,"stock":w.stock[0],"price":w.price(0),"reports":w.reports.len(),"local":id!=0&&w.local(0,id)});
        view["phase"] = json!(self.phase);
        view["remaining"] = json!(self.arrival);
        view
    }
}
pub fn run() {
    let mut s = Session {
        world: start(7, "control"),
        arrival: None,
        phase: 0,
        saves: Default::default(),
        undo: Default::default(),
    };
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line == "quit" {
            break;
        }
        let mut a = line.split_whitespace();
        let id = a
            .next()
            .and_then(|x| x.parse().ok())
            .filter(|&i: &usize| i < 50);
        let cmd = a.next().unwrap_or("");
        let arg = a.next().and_then(|x| x.parse().ok());
        let result = match id {
            Some(i) => s.command(i, cmd, arg, a.next().unwrap_or("")),
            None => Err("Invalid villager"),
        };
        s.world.check();
        let data = serde_json::to_vec(&s.view(id.unwrap_or(0), result)).unwrap();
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
    fn closed_setup_with_inbound_worker() {
        // Stage the inbound trip directly so new economics can change routines.
        let mut w = start(4, "free");
        w.place(4, 0);
        w.clock.cancel(4);
        let t = w.clock.now + w.travel(4, 1);
        w.clock.add(t, 4);
        w.stage_shut_workshop();
        assert!(
            w.clock
                .entries
                .iter()
                .any(|&(at, _, id)| id == 4 && at == t + 6)
        );
        w.damage(Some(0), 1, 100);
        w.advance(0);
        assert!(w.door_closed && w.situations[&2].noise.is_some());
        assert!(!w.toggle_door());
        w.advance(DAY);
        w.check();
    }
    #[test]
    fn interactions_require_presence_and_recheck_before_payment() {
        let mut w = start(7, "control");
        let before = w.hash();
        for (verb, id) in [
            ("give", 0),
            ("give", 500),
            ("give", 3),
            ("bread", 1),
            ("take", 0),
            ("bench", 0),
            ("latch", 1),
        ] {
            assert!(interact(&mut w, verb, id).is_err());
            assert_eq!(before, w.hash());
        }
        let balance = w.people[0].coins;
        let thomas = w.people[1].coins;
        interact(&mut w, "give", 1).unwrap();
        assert_eq!(w.people[0].coins, balance - 1);
        assert_eq!(w.people[1].coins, thomas + 1);
        assert!(w.local(0, 2));
        interact(&mut w, "latch", 0).unwrap();
        assert!(!w.local(0, 2));
        assert!(interact(&mut w, "give", 2).is_err());
        w.clock.cancel(1);
        w.people[1].plan = 0;
        w.people[1].fatigue = 150;
        w.people[1].hunger = 0;
        w.clock.add(w.clock.now + 1, 1);
        let mut reference = w.clone();
        reference.advance(1);
        assert!(!reference.local(0, 1));
        interact(&mut w, "give", 1).unwrap();
        assert_eq!(w.hash(), reference.hash());
    }
    #[test]
    fn plane_custody_and_market_purchase() {
        let mut w = start(7, "control");
        w.advance(386);
        let owner = w.plane.owner;
        interact(&mut w, "take", 0).unwrap();
        assert_eq!(w.plane.holder(), Some(0));
        interact(&mut w, "put", 0).unwrap();
        assert!(interact(&mut w, "take", 0).is_err());
        interact(&mut w, "take", 1).unwrap();
        interact(&mut w, "bench", 0).unwrap();
        assert_eq!(w.plane.location, Location::Bench);
        assert_eq!(owner, w.plane.owner);
        w.player("go 0");
        assert!(interact(&mut w, "latch", 0).is_err());
        let price = w.price(0);
        let coins = w.people[0].coins;
        let bread = w.people[0].inventory[0];
        assert!(interact(&mut w, "bread", 99).is_err());
        interact(&mut w, "bread", price as usize).unwrap();
        assert_eq!(w.people[0].coins, coins - price);
        assert_eq!(w.people[0].inventory[0], bread + 1);
        w.check();
    }
    #[test]
    fn every_player_route_has_a_continuous_timed_path() {
        let mut w = start(7, "control");
        for from in 0..w.places.len() {
            w.place(0, from);
            for to in 0..w.places.len() {
                if to == from {
                    continue;
                }
                let path = w.path_to(0, Some(to));
                assert_eq!(path[0][2], w.trip_minutes(0, to) as f64);
                assert_eq!(path[0][..2], w.waypoints(0)[0][..2]);
                assert!(path.windows(2).all(|ab| ab[0][2] > ab[1][2]));
                w.place(0, to);
                assert_eq!(path.last().unwrap(), &w.waypoints(0)[0]);
                w.place(0, from);
            }
        }
    }
    #[test]
    fn walking_uses_the_same_clock_and_presence_as_an_npc_trip() {
        let mut s = Session {
            world: start(7, "control"),
            arrival: None,
            phase: 0,
            saves: Default::default(),
            undo: Default::default(),
        };
        assert!(s.world.local(0, 1));
        let before = s.world.hash();
        for (id, dest) in [(1, 0), (0, 1), (0, 999)] {
            assert!(s.command(id, "walk", Some(dest), "").is_err());
            assert_eq!(before, s.world.hash());
        }
        for dest in [0, 2, 1] {
            let mut reference = s.world.clone();
            let minutes = reference.travel(0, dest);
            assert_eq!(
                s.view(0, Ok(""))["routes"][dest][2].as_f64(),
                Some(minutes as f64)
            );
            s.command(0, "walk", Some(dest as u64), "").unwrap();
            assert!(!s.world.local(0, 1));
            for cmd in ["save", "back", "walk", "kill", "step", "new"] {
                assert!(s.command(0, cmd, Some(2), "control").is_err());
            }
            s.command(0, "tick", Some(minutes - 1), "").unwrap();
            assert_eq!(s.view(0, Ok(""))["cast"][0][3], 1);
            assert!(s.view(0, Ok(""))["nearby"].as_array().unwrap().is_empty());
            s.command(0, "tick", Some(5), "").unwrap();
            reference.advance(minutes);
            reference.place(0, dest);
            reference.people[0].activity = "present".into();
            assert_eq!(s.world.hash(), reference.hash());
            s.world.check();
        }
        for _ in 0..3 {
            s.command(0, "back", None, "").unwrap();
        }
        assert_eq!(before, s.world.hash());
    }
    #[test]
    fn pulse_partition_keeps_departure_phase_and_world() {
        let mut hashes = vec![];
        for chunk in [720, 3600, 7109, 30 * MINUTE] {
            let mut s = Session {
                world: start(7, "control"),
                phase: 0,
                arrival: None,
                saves: Default::default(),
                undo: Default::default(),
            };
            s.command(0, "pulse", Some(1800), "").unwrap();
            s.command(0, "save", Some(0), "").unwrap();
            s.command(0, "walk", Some(0), "").unwrap();
            let mut left = 25 * MINUTE + 37;
            while left > 0 {
                let n = left.min(chunk);
                s.command(0, "pulse", Some(n), "").unwrap();
                left -= n;
            }
            assert_eq!(s.phase, 1837);
            assert_eq!(s.world.people[0].site, 0);
            let mut reference = start(7, "control");
            reference.player("go 0");
            reference.people[0].activity = "present".into();
            reference.advance(7);
            assert_eq!(s.world.hash(), reference.hash());
            hashes.push(s.world.hash());
            s.command(0, "load", Some(0), "").unwrap();
            assert_eq!(s.phase, 1800);
            s.command(0, "walk", Some(0), "").unwrap();
            s.command(0, "pulse", Some(18 * MINUTE - 1), "").unwrap();
            assert_eq!(s.arrival, Some(1));
            assert!(!s.world.local(0, 5));
            s.command(0, "pulse", Some(1), "").unwrap();
            assert_eq!(s.arrival, None);
            s.command(0, "back", None, "").unwrap();
            assert_eq!(s.phase, 1800);
            assert_eq!(s.world.people[0].site, 1);
            for n in [0, u64::MAX] {
                assert!(s.command(0, "pulse", Some(n), "").is_err());
            }
        }
        assert!(hashes.windows(2).all(|pair| pair[0] == pair[1]));
    }
    #[test]
    fn branch_and_restore() {
        let mut s = Session {
            world: start(7, "control"),
            arrival: None,
            phase: 0,
            saves: Default::default(),
            undo: Default::default(),
        };
        let before = s.world.hash();
        assert!(s.command(3, "kill", None, "").is_err());
        assert_eq!(before, s.world.hash());
        s.command(2, "save", Some(0), "").unwrap();
        s.command(1, "kill", None, "").unwrap();
        assert_eq!(s.world.people[2].activity, "flee");
        s.command(2, "step", Some(61), "").unwrap();
        let mut reference = start(7, "witness");
        reference.advance(61);
        assert_eq!(s.world.hash(), reference.hash());
        s.command(2, "back", None, "").unwrap();
        assert_eq!(s.world.clock.now, 180 * DAY + 600);
        assert_eq!(s.world.people[1].health, 0);
        s.command(2, "back", None, "").unwrap();
        assert_eq!(before, s.world.hash());
        assert!(s.command(2, "back", None, "").is_err());
        s.command(2, "new", Some(18), "free").unwrap();
        s.command(2, "load", Some(0), "").unwrap();
        assert_eq!(before, s.world.hash());
        s.command(2, "gift", None, "").unwrap();
        s.command(2, "shortage", None, "").unwrap();
        assert_eq!(s.world.stock[0], 0);
        assert!(s.command(2, "shortage", None, "").is_err());
        s.command(2, "step", Some(43200), "").unwrap();
        s.world.check();
        for _ in 0..15 {
            s.command(2, "tick", Some(16), "").unwrap();
        }
        assert_eq!(s.undo.len(), 12);
        s.command(2, "load", Some(0), "").unwrap();
        assert!(s.undo.is_empty());
    }
}
