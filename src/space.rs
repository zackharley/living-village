//! Shared workshop geometry and timed routes for the fifty-person valley.
use super::*;
use std::sync::LazyLock;
type Point = [f64; 2];
#[derive(Deserialize)]
struct Plan {
    blocks: Vec<[f64; 5]>,
    roads: Vec<Vec<Point>>,
    door: [f64; 4],
    walls: Vec<[f64; 4]>,
}
static MAP: LazyLock<Plan> =
    LazyLock::new(|| serde_json::from_str(include_str!("../visual/streets.json")).unwrap());

// Stable work stations. No identity or role confers knowledge.
fn station(i: Id) -> Point {
    match i % 8 {
        0 => [-7.55, -1.05],
        1 => [-8.65, -1.85],
        2 => [-11.45, -1.5],
        3 => [-8.1, -0.35],
        4 => [-10.6, -0.45],
        5 => [-10.85, -2.4],
        6 => [-7.55, -2.5],
        _ => [-12.35, -0.5],
    }
}
fn west(i: Id) -> bool {
    station(i)[0] < MAP.door[0]
}
fn crosses(a: Point, b: Point, [x, z, u, v]: [f64; 4]) -> bool {
    let (axis, edge, lo, hi) = if x == u {
        (0, x, z.min(v), z.max(v))
    } else {
        (1, z, x.min(u), x.max(u))
    };
    if a[axis] == b[axis] {
        return false;
    }
    let t = (edge - a[axis]) / (b[axis] - a[axis]);
    (0.0..=1.0).contains(&t) && (lo..=hi).contains(&(a[1 - axis] + t * (b[1 - axis] - a[1 - axis])))
}
fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn spoke(i: Id, site: Id, closed: bool) -> Vec<Point> {
    let mut points = vec![];
    if site == 1 {
        points.push(station(i));
        if west(i) && closed {
            points.extend([[-11.5, 0.], [-11.5, 1.6], [-6., 1.6]]);
        } else {
            if west(i) {
                points.extend([[-10.4, -1.5], [-9.1, -1.5]])
            }
            points.push([-7.4, 0.]);
        }
    }
    if site == 0 {
        let row = i / 6;
        let x = (if i % 2 == 0 { 1. } else { -1. }) * (1. + 0.7 * ((i / 2) % 3) as f64);
        let z = if row < 6 {
            -1.45 - row as f64 * 0.96
        } else {
            1.55 + (row - 6) as f64 * 0.95
        };
        points.push([x, z]);
    }
    points.extend_from_slice(&MAP.roads[site]);
    if site != 0 && site != 1 {
        // Spread arrivals along the last metre of the accessible approach.
        let a = points[0];
        let b = points[1];
        let t = (i % 4) as f64 * 0.38 / distance(a, b).max(1.5);
        points[0] = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    }
    points
}
impl World {
    pub fn sight_line(&self, i: Id, j: Id) -> bool {
        let site = self.people[i].site;
        if site != self.people[j].site {
            return false;
        }
        if site != 1 {
            return true;
        }
        self.station_sight(i, j)
    }
    pub(crate) fn station_sight(&self, i: Id, j: Id) -> bool {
        let point = |id| {
            if id == 0 {
                self.body.unwrap_or_else(|| station(id))
            } else {
                station(id)
            }
        };
        let (a, b) = (point(i), point(j));
        !MAP.walls.iter().any(|&wall| crosses(a, b, wall))
            && !(self.door_closed && crosses(a, b, MAP.door))
    }
    pub fn room(&self, i: Id) -> &str {
        let p = &self.people[i];
        if p.destination.is_some() {
            return "On the road";
        }
        if p.site != 1 {
            return &self.places[p.site];
        }
        if (i == 0 && self.body.is_some_and(|p| p[0] < MAP.door[0])) || west(i) {
            "Stockroom"
        } else {
            "Bench room"
        }
    }
    /// Set the initial condition before the first observation. An inbound
    /// stockroom journey from prehistory needs the extra yard leg as well.
    pub fn stage_shut_workshop(&mut self) {
        self.stage(true);
        if !self.door_closed {
            self.door_closed = true;
            self.clock.entries = self
                .clock
                .entries
                .iter()
                .map(|&(t, ticket, i)| {
                    let extra = if self.people[i].destination == Some(1) {
                        self.leg(i, 1) - self.roads[1]
                    } else {
                        0
                    };
                    (t + extra, ticket, i)
                })
                .collect();
        }
    }
    pub fn toggle_door(&mut self) -> bool {
        if self.planning.kit_user.is_some_and(west)
            || matches!(self.plane.location,Location::Using{actor} if west(actor))
        {
            return false;
        }
        // Reserve the chosen route until arrival, including the way round the yard.
        if self.people.iter().enumerate().any(|(i, p)| {
            p.destination
                .is_some_and(|d| (p.site == 1 || d == 1) && west(i))
        }) {
            return false;
        }
        if self
            .body
            .is_some_and(|p| !self.door_closed && !free(p, true))
        {
            return false;
        }
        self.door_closed = !self.door_closed;
        self.record(
            0,
            None,
            if self.door_closed {
                "workshop door shut"
            } else {
                "workshop door opened"
            },
            &[],
        );
        self.events.back_mut().unwrap().site = 1;
        true
    }
    fn leg(&self, i: Id, s: Id) -> u64 {
        self.roads[s]
            + if self.door_closed && s == 1 && west(i) {
                6
            } else {
                0
            }
    }
    pub fn trip_minutes(&self, i: Id, to: Id) -> u64 {
        if self.body.is_some() && to != self.people[i].site {
            return self.metre_route(i, to)[0][2] as u64;
        }
        self.leg(i, self.people[i].site) + self.leg(i, to)
    }
    // Each waypoint carries minutes remaining. Godot interpolates along the
    // same edges, preserving the seeded cost on each side of the market.
    pub fn floor_anchor(&self) -> Option<[f64; 2]> {
        if let Location::Floor { site, station } = self.plane.location {
            if station == 0 && self.drop_point.is_some() {
                return self.drop_point;
            }
            return Some(spoke(station, site, self.door_closed)[0]);
        }
        None
    }
    pub fn waypoints(&self, i: Id) -> Vec<[f64; 3]> {
        let p = &self.people[i];
        return self.path_to(i, p.destination);
    }
    pub fn path_to(&self, i: Id, destination: Option<Id>) -> Vec<[f64; 3]> {
        let p = &self.people[i];
        let mut line = spoke(i, p.site, self.door_closed);
        let Some(dest) = destination.filter(|&d| d != p.site) else {
            return vec![[line[0][0], line[0][1], 0.]];
        };
        if self.body.is_some() {
            return self.metre_route(i, dest);
        }
        let mut end = spoke(i, dest, self.door_closed);
        end.reverse();
        if p.site == 0 {
            end.insert(0, line[0]);
            line.clear()
        }
        if dest == 0 {
            line.push(*end.last().unwrap());
            end.clear()
        }
        let mut path = vec![];
        let mut time = self.trip_minutes(i, dest) as f64;
        for (s, part) in [(p.site, line), (dest, end)] {
            if part.is_empty() {
                continue;
            }
            let cost = self.leg(i, s) as f64;
            let len: f64 = part.windows(2).map(|w| distance(w[0], w[1])).sum();
            let mut travelled = 0.;
            for (k, &[x, z]) in part.iter().enumerate() {
                if k > 0 {
                    travelled += distance(part[k - 1], part[k])
                }
                if k != 0 || path.is_empty() {
                    path.push([x, z, time - cost * (travelled / len.max(0.001))]);
                }
            }
            time -= cost;
        }
        path
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_respect_walls_and_clock() {
        let mut w = World::new(7, 50);
        for shut in [true, false] {
            w.door_closed = shut;
            for i in 0..50 {
                for site in 0..30 {
                    if site == 1 {
                        continue;
                    }
                    for (from, to) in [(1, site), (site, 1)] {
                        w.place(i, from);
                        let cost = w.travel(i, to);
                        let path = w.waypoints(i);
                        assert_eq!(path[0][2], cost as f64);
                        assert_eq!(path.last().unwrap()[2], 0.);
                        for pair in path.windows(2) {
                            let [x, z, t] = pair[0];
                            let [u, v, next] = pair[1];
                            assert!(t > next, "{i} {from} {to} {pair:?}");
                            for &wall in &MAP.walls {
                                assert!(!crosses([x, z], [u, v], wall), "{pair:?} {wall:?}")
                            }
                            if shut {
                                assert!(!crosses([x, z], [u, v], MAP.door))
                            }
                        }
                    }
                }
            }
        }
    }
}

impl World {
    // Sound can interrupt an activity without identifying a victim or source.
    pub(crate) fn hear_impact(&mut self, i: Id, v: Id, cause: u64) {
        let mut reach = 6.0;
        if self.door_closed && west(i) != west(v) {
            reach -= 1.5
        }
        if self.people[i].activity == "sleep" {
            reach -= 1.0
        }
        if distance(station(i), station(v)) > reach {
            return;
        }
        let e = self.record(i, None, "heard a crash", &[cause]);
        self.people[i].emotions[0] = self.people[i].emotions[0].max(38);
        self.situations.entry(i).or_default().noise = Some((self.clock.now, e));
        self.interrupt(i, e);
    }
}

// Physical sessions use metres. One calendar minute takes five seconds of play.
pub const WALK_SPEED: f64 = 1.4;
pub const STALL: Point = [-4.1, -4.0];
pub const BENCH: Point = [-7.61, -3.35];
pub const LATCH: Point = [-9.75, -1.5];
fn obstructed(a: Point, b: Point, closed: bool) -> bool {
    MAP.walls.iter().any(|&wall| crosses(a, b, wall)) || (closed && crosses(a, b, MAP.door))
}
fn free([x, z]: Point, closed: bool) -> bool {
    let radius = 0.23;
    if x.abs() > 40. || !(-27.5..=25.).contains(&z) {
        return false;
    }
    let near = |&[a, b, c, d]: &[f64; 4]| {
        (x - x.clamp(a.min(c), a.max(c))).hypot(z - z.clamp(b.min(d), b.max(d))) < radius
    };
    if MAP.walls.iter().any(near) || closed && near(&MAP.door) {
        return false;
    }
    if (-12.9..-7.).contains(&x) && (-4.0..-2.94).contains(&z) {
        return false;
    }
    !MAP.blocks.iter().any(|&[cx, cz, angle, w, d]| {
        let (s, c) = angle.sin_cos();
        let (u, v) = (x - cx, z - cz);
        (u * c - v * s).abs() < w / 2. + radius && (-d - radius..radius).contains(&(u * s + v * c))
    })
}

impl World {
    pub fn enable_field(&mut self) {
        for p in &mut self.people {
            p.remember_duties = true;
        }
        // Retain the seeded history but start trips still in flight on metre-based routes.
        for i in 1..self.people.len() {
            self.needs_at.insert(i, self.clock.now);
        }
        self.body = Some(self.waypoints(0)[0][..2].try_into().unwrap());
        self.clock.entries = self
            .clock
            .entries
            .iter()
            .map(|&(t, k, i)| {
                let eta = self.people[i].destination.map_or_else(
                    || {
                        let cap = match self.people[i].activity.as_str() {
                            "eat" | "no food" | "work" | "visit" | "waiting for bench"
                            | "waiting for work" => self.task_delay(i),
                            _ => return t,
                        };
                        t.min(self.clock.now + 1 + draw(self.seed, self.clock.now, i, 504) % cap)
                    },
                    |s| self.clock.now + self.trip_minutes(i, s),
                );
                (eta, k, i)
            })
            .collect();
    }
    pub fn steer(&mut self, axis: Point, run: bool) {
        let Some(mut p) = self.body else { return };
        let length = axis[0].hypot(axis[1]);
        if !length.is_finite() || length == 0. || self.people[0].health == 0 {
            return;
        }
        for j in 0..2 {
            let mut next = p;
            next[j] += axis[j] / length * (if run { 3.2 } else { WALK_SPEED }) / 60.;
            if free(next, self.door_closed) {
                p = next
            }
        }
        self.body = Some(p);
        let site = if (-13.0..=-6.75).contains(&p[0]) && (-4.0..=1.).contains(&p[1]) {
            1
        } else if distance(p, STALL) < 2.0 {
            0
        } else {
            (0..self.places.len())
                .filter(|i| *i != 1)
                .min_by(|&a, &b| {
                    distance(p, MAP.roads[a][0]).total_cmp(&distance(p, MAP.roads[b][0]))
                })
                .unwrap()
        };
        if self.people[0].site != site {
            self.place(0, site);
        }
    }
    pub fn within(&self, point: Point, r: f64) -> bool {
        self.body
            .is_some_and(|p| distance(p, point) <= r && !obstructed(p, point, self.door_closed))
    }
    pub fn at_station(&self) -> bool {
        self.within(MAP.roads[self.people[0].site][0], 3.)
    }
    pub fn near_person(&self, i: Id) -> bool {
        self.within(self.duty(i, 0.).0, 2.0)
    }
    fn metre_route(&self, i: Id, to: Id) -> Vec<[f64; 3]> {
        let from = self.people[i].site;
        let mut line = field_spoke(i, from, self.door_closed);
        let mut end = field_spoke(i, to, self.door_closed);
        end.reverse();
        line.extend(end.into_iter().skip(1));
        line.dedup();
        let mut metres = 0.;
        let mut path: Vec<_> = line
            .iter()
            .enumerate()
            .map(|(k, &[x, z])| {
                if k > 0 {
                    metres += distance([x, z], line[k - 1]);
                }
                [x, z, metres / (WALK_SPEED * 5.)]
            })
            .collect();
        let duration = path.last().unwrap()[2].ceil().max(1.);
        for pt in &mut path {
            pt[2] = duration - pt[2];
        }
        path
    }
}

// Spread workers around the site entrance and use the same approach on
// arrival and departure. Keep clearance from the baked architecture.
fn field_spoke(i: Id, site: Id, closed: bool) -> Vec<Point> {
    let mut line = spoke(i, site, closed);
    if site > 1 {
        let home = MAP.roads[site][0];
        let index = (i * 17) % 49;
        let delta = [(index % 7) as f64 - 3., (index / 7) as f64 - 3.];
        let offset = |scale: f64| [home[0] + delta[0] * scale, home[1] + delta[1] * scale];
        let mut step = 0;
        for k in 1..=9 {
            if !free(offset(k as f64 * 0.084), closed) {
                break;
            }
            step = k;
        }
        line[0] = home;
        if step > 0 {
            line.insert(0, offset(step as f64 * 0.084));
        }
    }
    line
}
impl World {
    pub fn duty(&self, i: Id, phase: f64) -> (Point, &str) {
        let p = &self.people[i];
        let base = field_spoke(i, p.site, self.door_closed)[0];
        if p.activity != "work" || p.site <= 1 || p.destination.is_some() {
            return (base, &p.activity);
        }
        // A short hand-carry trip to the supply point between batches.
        let due = self
            .clock
            .entries
            .iter()
            .find(|e| e.2 == i)
            .map_or(0, |e| e.0 - self.clock.now);
        let cycle = 8 + i % 6;
        let seconds = ((due as f64 - phase) * 5.).rem_euclid(cycle as f64 * 5.);
        let supply = MAP.roads[p.site][0];
        let metres = distance(base, supply);
        let d = metres / WALK_SPEED;
        if metres < 0.35 || seconds < 1. || seconds > 2. * d + 3. {
            return (base, &p.activity);
        }
        let fraction = ((seconds - 1.) / d)
            .min((2. * d + 3. - seconds) / d)
            .min(1.);
        let point = [
            base[0] + (supply[0] - base[0]) * fraction,
            base[1] + (supply[1] - base[1]) * fraction,
        ];
        (
            point,
            if seconds < 1. + d {
                "carrying supplies"
            } else if seconds < 3. + d {
                "collecting supplies"
            } else {
                "fetching supplies"
            },
        )
    }
}
