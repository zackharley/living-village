//! A single workshop plane. Its location is exclusive and independent of title.
use super::*;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind")]
pub enum Location {
    Bench,
    Using { actor: Id },
    Carried { actor: Id },
    Floor { site: Id, station: Id },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Plane {
    pub owner: Id,
    pub location: Location,
    pub found: Option<Id>,
    pub shifts: u64,
    pub missed: u64,
    pub changes: u64,
    pub log: VecDeque<(u64, Id, String, u64)>,
}
impl Default for Plane {
    fn default() -> Self {
        Self {
            owner: 1,
            location: Location::Bench,
            found: None,
            shifts: 0,
            missed: 0,
            changes: 0,
            log: VecDeque::new(),
        }
    }
}
impl Plane {
    pub fn holder(&self) -> Option<Id> {
        match self.location {
            Location::Carried { actor } | Location::Using { actor } => Some(actor),
            _ => None,
        }
    }
    fn note(&mut self, t: u64, i: Id, action: &str, cause: u64) {
        if self.log.len() == 16 {
            self.log.pop_front();
        }
        self.changes += 1;
        self.log.push_back((t, i, action.into(), cause));
    }
}

impl World {
    pub(crate) fn at_bench(&self, i: Id) -> bool {
        self.people.get(i).is_some_and(|p| {
            p.health > 0
                && p.destination.is_none()
                && p.site == 1
                && (!self.door_closed || self.room(i) == "Bench room")
        })
    }
    pub fn can_take_plane(&self, i: Id) -> bool {
        let Some(p) = self.people.get(i) else {
            return false;
        };
        if p.health == 0 || p.destination.is_some() {
            return false;
        }
        match self.plane.location {
            Location::Bench => self.at_bench(i),
            Location::Floor { site, station } => {
                p.site == site && (site != 1 || self.station_sight(i, station))
            }
            _ => false,
        }
    }
    pub fn can_set_plane(&self, i: Id) -> bool {
        self.plane.holder() == Some(i) && self.people[i].destination.is_none()
    }
    pub fn can_return_plane(&self, i: Id) -> bool {
        self.can_set_plane(i) && self.at_bench(i)
    }
    fn move_plane(&mut self, loc: Location, i: Id, action: &str, cause: u64) {
        self.plane.location = loc;
        self.plane.found = None;
        self.plane.note(self.clock.now, i, action, cause);
    }
    pub(crate) fn notice_plane(&mut self, i: Id) {
        if self.plane.found.is_none()
            && matches!(self.plane.location, Location::Floor { .. })
            && self.can_take_plane(i)
        {
            self.plane.found = Some(i);
            self.plane.note(self.clock.now, i, "found the plane", 0);
        }
    }
    pub fn pick_plane(&mut self, i: Id) -> bool {
        if !self.can_take_plane(i) {
            return false;
        }
        self.notice_plane(i);
        if !self.plane_right(i) {
            self.record(i, Some(self.plane.owner), "theft", &[]);
        }
        self.move_plane(Location::Carried { actor: i }, i, "picked up the plane", 0);
        true
    }
    pub fn set_plane(&mut self, i: Id, bench: bool) -> bool {
        if !self.can_set_plane(i) || (bench && !self.at_bench(i)) {
            return false;
        }
        if self.plane.location == (Location::Using { actor: i }) {
            self.people[i].activity = "rest".into()
        }
        if bench {
            self.move_plane(Location::Bench, i, "returned it to the bench", 0)
        } else {
            self.drop_plane(i, 0)
        }
        true
    }
    pub(crate) fn loan_plane(&mut self, from: Id, to: Id) {
        assert!(
            from != 0
                && from != to
                && self.local(from, to)
                && self.plane.location == (Location::Carried { actor: from })
        );
        self.move_plane(Location::Carried { actor: to }, to, "borrowed the plane", 0)
    }
    pub(crate) fn drop_plane(&mut self, i: Id, cause: u64) {
        if i == 0 && self.plane.holder() == Some(0) {
            self.drop_point = self.body;
        }
        if self.planning.kit_user == Some(i) {
            self.planning.kit_user = None
        }
        if self.plane.holder() == Some(i) {
            self.move_plane(
                Location::Floor {
                    site: self.people[i].site,
                    station: i,
                },
                i,
                "dropped the plane",
                cause,
            );
        }
    }
    pub(crate) fn finish_capital(&mut self, i: Id) {
        if let Some(c) = &mut self.production {
            for t in &mut c.planes {
                if t.user == Some(i) {
                    t.user = None;
                }
            }
        }
    }
    pub(crate) fn finish_plane(&mut self, i: Id) {
        self.finish_capital(i);
        if self.planning.kit_user == Some(i) {
            self.planning.kit_user = None
        }
        if self.plane.location == (Location::Using { actor: i }) {
            self.move_plane(Location::Bench, i, "finished at the bench", 0);
        }
    }
    pub(crate) fn start_plane(&mut self, i: Id) -> bool {
        if !self.plane_right(i) && !self.permission(i) {
            return false;
        }
        if !self.at_bench(i)
            || !(self.can_take_plane(i) || self.plane.location == (Location::Carried { actor: i }))
        {
            return false;
        }
        self.notice_plane(i);
        self.move_plane(
            Location::Using { actor: i },
            i,
            "started using the plane",
            0,
        );
        true
    }
    pub(crate) fn inherit_plane(&mut self, v: Id, h: Id, event: u64) {
        if self.plane.owner == v {
            self.plane.owner = h;
            self.plane
                .note(self.clock.now, h, "inherited the plane", event);
        }
    }
    pub(crate) fn check_plane(&self) {
        if let Some(i) = self.planning.kit_user {
            assert!(self.at_bench(i) && !matches!(self.plane.location, Location::Using { .. }))
        }
        assert!(self.plane.owner < self.people.len() && self.plane.log.len() <= 16);
        if let Some(i) = self.plane.holder() {
            assert!(self.people[i].health > 0)
        }
        match self.plane.location {
            Location::Using { actor } => assert!(self.at_bench(actor)),
            Location::Floor { site, station } => {
                assert!(site < self.places.len() && station < self.people.len())
            }
            _ => {}
        }
    }
}
