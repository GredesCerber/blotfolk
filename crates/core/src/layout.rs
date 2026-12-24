//! Geometry shared by every world: three floors, one staircase in the middle and
//! numbered spots for each kind of work. Worlds decide only what stands there.

use crate::event::{Action, Role};

/// A kind of spot. What it looks like is up to the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Place {
    /// Where agents come in and go out.
    Door,
    /// Where main chats sit; agents bring their results here.
    Lead,
    Read,
    Search,
    Browse,
    /// The advisor's own room.
    Study,
    Write,
    Run,
    /// The board with tasks.
    Board,
    /// Where those who wait sit.
    Rest,
    /// In front of the monster that a failed check lets out.
    Fight,
}

impl Place {
    pub const ALL: [Place; 11] = [
        Place::Door,
        Place::Lead,
        Place::Read,
        Place::Search,
        Place::Browse,
        Place::Study,
        Place::Write,
        Place::Run,
        Place::Board,
        Place::Rest,
        Place::Fight,
    ];

    /// Where a role goes when it has not done anything yet.
    pub fn home(role: Role) -> Place {
        match role {
            Role::Scout => Place::Search,
            Role::Reader | Role::Reviewer => Place::Read,
            Role::Advisor => Place::Study,
            Role::Fixer => Place::Run,
            Role::Planner => Place::Board,
            Role::Maker | Role::Other => Place::Write,
        }
    }

    /// Where an action is done; `None` means "stay where you are".
    pub fn of(action: Action, role: Role) -> Option<Place> {
        if role == Role::Advisor && !matches!(action, Action::Waiting | Action::Reporting) {
            return Some(Place::Study);
        }
        Some(match action {
            Action::Thinking => return None,
            Action::Reading => Place::Read,
            Action::Searching => Place::Search,
            Action::Browsing => Place::Browse,
            Action::Writing => Place::Write,
            Action::Running => Place::Run,
            Action::Delegating => Place::Board,
            Action::Waiting => Place::Rest,
            Action::Reporting => Place::Lead,
        })
    }
}

/// One spot for one actor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    /// 0 is the ground floor.
    pub floor: usize,
    pub x: i32,
    /// Looks to the left.
    pub left: bool,
    /// Stands behind furniture: the front layer covers its lower half.
    pub behind: bool,
}

const fn spot(floor: usize, x: i32, left: bool, behind: bool) -> Spot {
    Spot {
        floor,
        x,
        left,
        behind,
    }
}

/// Scene size in logical pixels.
pub const WIDTH: i32 = 480;
pub const HEIGHT: i32 = 300;

/// Height of the feet on each floor, ground floor first.
pub const FLOORS: [i32; 3] = [288, 194, 100];
/// Distance between floors.
pub const STOREY: i32 = 94;
/// Thickness of the slab under a floor.
pub const SLAB: i32 = 8;

/// Rooms left and right of the staircase: x of the first and the last pixel.
pub const LEFT_ROOM: (i32, i32) = (8, 201);
pub const RIGHT_ROOM: (i32, i32) = (279, 471);
pub const STAIRWELL: (i32, i32) = (202, 278);

/// Flight `n` goes from floor `n` at `.0` to floor `n + 1` at `.1`.
pub const STAIRS: [(i32, i32); 2] = [(212, 268), (268, 212)];

/// The board with tasks on the wall of the middle floor.
pub const WALL_BOARD: Area = Area {
    left: 151,
    top: 108,
    right: 200,
    bottom: 166,
};

/// A rectangle of the scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub fn contains(&self, (x, y): &(i32, i32)) -> bool {
        (self.left..self.right).contains(x) && (self.top..self.bottom).contains(y)
    }
}

pub const DOOR_X: i32 = 20;
/// Where the monster stands; it looks to the left.
pub const MONSTER_X: i32 = 448;

const DOOR: [Spot; 1] = [spot(0, DOOR_X, false, false)];
const LEAD: [Spot; 4] = [
    spot(1, 30, false, true),
    spot(1, 66, false, true),
    spot(1, 102, false, true),
    spot(1, 138, false, true),
];
const READ: [Spot; 4] = [
    spot(2, 30, false, false),
    spot(2, 58, false, false),
    spot(2, 86, true, false),
    spot(2, 112, true, false),
];
const SEARCH: [Spot; 3] = [
    spot(2, 140, false, false),
    spot(2, 162, false, false),
    spot(2, 184, true, false),
];
const BROWSE: [Spot; 3] = [
    spot(2, 296, false, false),
    spot(2, 344, true, false),
    spot(2, 366, true, false),
];
const STUDY: [Spot; 2] = [spot(2, 436, true, true), spot(2, 402, false, false)];
const WRITE: [Spot; 6] = [
    spot(1, 298, false, true),
    spot(1, 328, false, true),
    spot(1, 358, false, true),
    spot(1, 388, false, true),
    spot(1, 418, false, true),
    spot(1, 448, false, true),
];
const RUN: [Spot; 4] = [
    spot(0, 296, false, false),
    spot(0, 322, false, false),
    spot(0, 348, false, false),
    spot(0, 374, false, false),
];
const BOARD: [Spot; 2] = [spot(1, 172, false, false), spot(1, 192, true, false)];
const REST: [Spot; 6] = [
    spot(0, 58, false, false),
    spot(0, 82, true, false),
    spot(0, 104, false, false),
    spot(0, 128, true, false),
    spot(0, 150, false, false),
    spot(0, 174, true, false),
];
const FIGHT: [Spot; 2] = [spot(0, 418, false, false), spot(0, 402, false, false)];

/// The spots of a place, best first.
pub fn spots(place: Place) -> &'static [Spot] {
    match place {
        Place::Door => &DOOR,
        Place::Lead => &LEAD,
        Place::Read => &READ,
        Place::Search => &SEARCH,
        Place::Browse => &BROWSE,
        Place::Study => &STUDY,
        Place::Write => &WRITE,
        Place::Run => &RUN,
        Place::Board => &BOARD,
        Place::Rest => &REST,
        Place::Fight => &FIGHT,
    }
}

/// Spot number `index` of a place. Numbers past the last spot give a second row that
/// stands in front of the furniture between the regular spots.
pub fn spot_at(place: Place, index: usize) -> Spot {
    let all = spots(place);
    let base = all[index % all.len()];
    match index / all.len() {
        0 => base,
        row => {
            let (first, last) = if base.x < STAIRWELL.0 {
                LEFT_ROOM
            } else {
                RIGHT_ROOM
            };
            // Between the regular spots: first in the middle, then at the quarters.
            let gap = all.get(1).map_or(20, |next| (next.x - all[0].x).abs());
            let aside = [gap * 3 / 4, gap / 2, gap / 4][row % 3];
            Spot {
                x: (base.x + aside).clamp(first + 8, last - 8),
                behind: false,
                ..base
            }
        }
    }
}

/// The place at a point of the scene: the one whose spots are the nearest. `None` on the
/// stairs.
pub fn place_at(x: i32, y: i32) -> Option<Place> {
    if WALL_BOARD.contains(&(x, y)) {
        return Some(Place::Board);
    }
    let inside = |(first, last): (i32, i32)| (first..=last).contains(&x);
    if !inside(LEFT_ROOM) && !inside(RIGHT_ROOM) {
        return None;
    }
    let floor = FLOORS
        .iter()
        .position(|feet| (feet - STOREY + SLAB..=*feet).contains(&y))?;
    let far = |place: &Place| {
        let monster = (*place == Place::Fight).then_some((0, MONSTER_X));
        let all = spots(*place).iter().map(|s| (s.floor, s.x)).chain(monster);
        let here = all.filter(|(f, _)| *f == floor);
        here.map(|(_, spot)| (spot - x).abs()).min()
    };
    let near = Place::ALL.into_iter().filter_map(|p| Some((far(&p)?, p)));
    near.min_by_key(|(far, _)| *far).map(|(_, place)| place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_is_found_at_its_spots() {
        for place in Place::ALL {
            for s in spots(place) {
                assert_eq!(place_at(s.x, FLOORS[s.floor] - 12), Some(place), "{s:?}");
            }
        }
        assert_eq!(place_at(MONSTER_X, 260), Some(Place::Fight));
        assert_eq!(place_at(160, 120), Some(Place::Board));
        assert_eq!(place_at(240, 150), None, "the stairs");
        assert_eq!(place_at(100, -5), None);
    }

    #[test]
    fn spots_are_inside_their_rooms() {
        for place in Place::ALL {
            for s in spots(place) {
                let inside = |(a, b): (i32, i32)| s.x > a && s.x < b;
                assert!(inside(LEFT_ROOM) || inside(RIGHT_ROOM), "{place:?} {s:?}");
                assert!(s.floor < FLOORS.len());
            }
        }
    }

    #[test]
    fn a_full_place_grows_a_second_row() {
        let n = spots(Place::Write).len();
        let extra = spot_at(Place::Write, n);
        assert!(spot_at(Place::Write, 0).behind);
        assert!(!extra.behind);
        assert_eq!(extra.x, spots(Place::Write)[0].x + 15);
        for place in Place::ALL {
            for index in [5, 30, 200, usize::MAX] {
                let x = spot_at(place, index).x;
                let inside = |(a, b): (i32, i32)| x > a && x < b;
                assert!(inside(LEFT_ROOM) || inside(RIGHT_ROOM), "{place:?} {index}");
            }
        }
    }

    #[test]
    fn the_advisor_stays_in_the_study() {
        assert_eq!(
            Place::of(Action::Reading, Role::Advisor),
            Some(Place::Study)
        );
        assert_eq!(
            Place::of(Action::Reporting, Role::Advisor),
            Some(Place::Lead)
        );
        assert_eq!(Place::of(Action::Thinking, Role::Maker), None);
    }
}
