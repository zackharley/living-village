//! Same fixed steps for the local renderer and unattended input replays.
use crate::observer::{available, interact, start};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use village::*;

struct Field {
    w: World,
    frame: u64,
}
impl Field {
    fn new(seed: u64, case: &str) -> Self {
        let mut w = if matches!(case, "control" | "free") {
            let mut w = World::new(seed, 50);
            w.advance(179 * DAY + 600);
            w.enable_field();
            w.advance(DAY);
            if case == "control" {
                w.scenario("control");
                w.body = Some([-7.55, -1.05]);
            }
            w
        } else {
            let mut w = start(seed, case);
            w.enable_field();
            w
        };
        w.advance(0);
        Self { w, frame: 0 }
    }
    fn step(&mut self, n: u64, axis: [f64; 2], run: bool) {
        for _ in 0..n {
            self.w.steer(axis, run);
            self.frame += 1;
            if self.frame % 300 == 0 {
                self.w.advance(1);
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
        if verb == "give" && (id >= 50 || !self.w.within(self.position(id), 2.)) {
            return "Out of reach".into();
        }
        interact(&mut self.w, verb, id).unwrap_or_else(|e| e).into()
    }
    fn view(&self, message: String) -> Value {
        let w = &self.w;
        let p = &w.people[0];
        let mut actions = vec![];
        let mut offer = |verb: &str, id: usize, label: String| {
            if available(w, verb, id) {
                actions.push(json!([verb, id, label]));
            }
        };
        for i in 1..50 {
            if !w.within(self.position(i), 2.) {
                continue;
            }
            offer("give", i, format!("Give {} one coin", w.people[i].name));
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
        let cast: Vec<_> = w
            .people
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let [x, z] = self.position(i);
                json!([
                    a.name,
                    x,
                    z,
                    self.w.duty(i, (self.frame % 300) as f64 / 300.).1,
                    a.health,
                    JOBS[a.job],
                    a.destination.is_some()
                ])
            })
            .collect();
        json!({"cast":cast,"seconds":w.clock.now*60+self.frame%300/5,"place":w.room(0),"closed":w.door_closed,"coins":p.coins,"bread":p.inventory[0],"actions":actions,"message":message,"plane":w.plane.location,"floor":w.floor_anchor(),"seed":w.seed.to_string(),"events":w.events.iter().rev().take(10).collect::<Vec<_>>()})
    }
}
pub fn run(seed: u64, case: &str) {
    let mut game = Field::new(seed, case);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line == "quit" {
            break;
        }
        let message = match serde_json::from_str::<(u64, f64, f64, bool, String, usize)>(&line) {
            Ok((n, x, z, run, verb, id)) if n <= 3600 => {
                game.step(n, [x, z], run);
                if verb.is_empty() {
                    String::new()
                } else {
                    game.action(&verb, id)
                }
            }
            _ => "Invalid input".into(),
        };
        game.w.check();
        let data = serde_json::to_vec(&game.view(message)).unwrap();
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
