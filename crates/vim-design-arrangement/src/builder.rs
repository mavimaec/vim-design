//! Constructors for writing an arrangement, and the geometry a house is
//! checked against, in Rust rather than JSON.
//!
//! Each type gets a `new` (or a named constructor such as
//! [`Part::split`] or [`Opening::door`]) for its required members and a
//! few consuming methods for the optional ones. They build exactly the
//! records the JSON reader builds: a house written here and the same
//! house read from a file compare equal (`tests/builder.rs`).
//!
//! ```
//! use vim_design_arrangement::builder::M2;
//! use vim_design_arrangement::record::{Arrangement, Part, Test};
//!
//! let arrangement = Arrangement::new("UA", "south")
//!     .storey(
//!         "ground",
//!         Part::split(
//!             "west_to_east",
//!             [
//!                 Part::room("living", "living").target(30 * M2),
//!                 Part::room("hall", "hall"),
//!             ],
//!         ),
//!     )
//!     .test(Test::new("t1", "area", ["ground.living"]).at_least(28 * M2));
//!
//! assert_eq!(arrangement.storeys.len(), 1);
//! assert_eq!(arrangement.tests[0].op.as_deref(), Some(">="));
//! ```
//!
//! Nothing here checks what it builds: a misspelt kind or a name that
//! points at nothing is the checker's to report, as it is for a file.

use crate::house::{Geometry, GeometryStair, GeometryStorey, Opening, Point, Room, Void};
use crate::record::{Arrangement, ItemSize, Part, Relation, RoomSpec, Site, Stair, Storey, Test};
use crate::vocabulary::{self, OPEN_BELOW, ROOM, SPLIT, STAIR};

/// One square metre in mm², the unit of `area` and of a room's target:
/// `14 * M2` is 14 m².
pub const M2: i64 = 1_000_000;

// ---- the record ---------------------------------------------------------

impl Arrangement {
    /// An empty arrangement at version 0 in the current format, on a
    /// site in `country` (`"UA"`, `"CA"`) whose street is on `street`
    /// (a side token).
    #[must_use]
    pub fn new(country: impl Into<String>, street: impl Into<String>) -> Self {
        Arrangement {
            format: vocabulary::FORMAT.to_owned(),
            version: 0,
            site: Site {
                country: country.into(),
                street: street.into(),
                septic: None,
            },
            storeys: Vec::new(),
            stairs: Vec::new(),
            relations: Vec::new(),
            tests: Vec::new(),
        }
    }

    /// Puts the septic tank on `side` of the site.
    #[must_use]
    pub fn septic(mut self, side: impl Into<String>) -> Self {
        self.site.septic = Some(side.into());
        self
    }

    /// Adds a storey above the ones already added (ground first).
    #[must_use]
    pub fn storey(mut self, name: impl Into<String>, plan: Part) -> Self {
        self.storeys.push(Storey {
            name: name.into(),
            plan,
        });
        self
    }

    /// Declares a stair. It must also appear, as [`Part::stair`], in the
    /// trees of both storeys it joins.
    #[must_use]
    pub fn stair(mut self, stair: Stair) -> Self {
        self.stairs.push(stair);
        self
    }

    #[must_use]
    pub fn relation(mut self, relation: Relation) -> Self {
        self.relations.push(relation);
        self
    }

    /// Adds a test; the checks answer tests in the order they are added.
    #[must_use]
    pub fn test(mut self, test: Test) -> Self {
        self.tests.push(test);
        self
    }
}

impl Part {
    /// A room of `kind` (`"bedroom"`, `"hall"`, ...) named `name` on its
    /// storey, with no target area.
    #[must_use]
    pub fn room(kind: impl Into<String>, name: impl Into<String>) -> Self {
        Part {
            room: Some(RoomSpec {
                kind: kind.into(),
                name: name.into(),
                target_mm2: None,
                under_flight: None,
            }),
            ..Part::of(ROOM)
        }
    }

    /// Sets a room's target area in mm² (see [`M2`]). A target is a
    /// preference, never a limit; write a test for a limit. On a part
    /// that is not a room it does nothing.
    #[must_use]
    pub fn target(mut self, mm2: i64) -> Self {
        if let Some(room) = self.room.as_mut() {
            room.target_mm2 = Some(mm2);
        }
        self
    }

    /// Says a room sits under the flight of `stair`. On a part that is
    /// not a room it does nothing.
    #[must_use]
    pub fn under_flight(mut self, stair: impl Into<String>) -> Self {
        if let Some(room) = self.room.as_mut() {
            room.under_flight = Some(stair.into());
        }
        self
    }

    /// A split: `parts` side by side in `order` (`"west_to_east"`,
    /// `"south_to_north"`, ...; see [`vocabulary::ORDERS`]).
    #[must_use]
    pub fn split(order: impl Into<String>, parts: impl IntoIterator<Item = Part>) -> Self {
        Part {
            order: Some(order.into()),
            parts: parts.into_iter().collect(),
            ..Part::of(SPLIT)
        }
    }

    /// The place of the stair named `stair` in this storey's tree.
    #[must_use]
    pub fn stair(stair: impl Into<String>) -> Self {
        Part {
            reference: Some(stair.into()),
            ..Part::of(STAIR)
        }
    }

    /// No floor here: the storey is open over `room_below`
    /// (`"ground.living"`).
    #[must_use]
    pub fn open_below(room_below: impl Into<String>) -> Self {
        Part {
            reference: Some(room_below.into()),
            ..Part::of(OPEN_BELOW)
        }
    }

    fn of(kind: &str) -> Self {
        Part {
            kind: kind.to_owned(),
            room: None,
            order: None,
            parts: Vec::new(),
            reference: None,
        }
    }
}

impl Stair {
    /// A stair from `foot` up to `head`, both room references
    /// (`"ground.hall"`, `"upper.landing"`).
    #[must_use]
    pub fn new(name: impl Into<String>, foot: impl Into<String>, head: impl Into<String>) -> Self {
        Stair {
            name: name.into(),
            foot: foot.into(),
            head: head.into(),
            side: None,
        }
    }

    /// The side of the storey the stair stands along.
    #[must_use]
    pub fn along(mut self, side: impl Into<String>) -> Self {
        self.side = Some(side.into());
        self
    }
}

impl Relation {
    /// A relation of `kind` (`"entrance"`, `"open_to"`, `"faces"`, ...)
    /// over `subjects`, in the order given.
    #[must_use]
    pub fn new(kind: impl Into<String>, subjects: impl IntoIterator<Item: Into<String>>) -> Self {
        Relation {
            kind: kind.into(),
            subjects: subjects.into_iter().map(Into::into).collect(),
            side: None,
        }
    }

    /// A side token, or a site reference (`"site.street"`).
    #[must_use]
    pub fn toward(mut self, side: impl Into<String>) -> Self {
        self.side = Some(side.into());
        self
    }
}

impl Test {
    /// `expect(function(subjects))` with no operator or limit yet. The
    /// functions are [`vocabulary::TEST_FUNCTIONS`]; `reachable` and
    /// `windows_face` need nothing more.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        function: impl Into<String>,
        subjects: impl IntoIterator<Item: Into<String>>,
    ) -> Self {
        Test {
            id: id.into(),
            function: function.into(),
            subjects: subjects.into_iter().map(Into::into).collect(),
            op: None,
            limit: None,
            side: None,
            item: None,
        }
    }

    /// `>= limit`, in the function's unit (mm, or mm² for `area`).
    #[must_use]
    pub fn at_least(self, limit: i64) -> Self {
        self.compared(">=", limit)
    }

    /// `<= limit`, in the function's unit.
    #[must_use]
    pub fn at_most(self, limit: i64) -> Self {
        self.compared("<=", limit)
    }

    /// Any operator of [`vocabulary::OPS`] and a limit.
    #[must_use]
    pub fn compared(mut self, op: impl Into<String>, limit: i64) -> Self {
        self.op = Some(op.into());
        self.limit = Some(limit);
        self
    }

    /// For `windows_face`: the side the windows must face.
    #[must_use]
    pub fn facing(mut self, side: impl Into<String>) -> Self {
        self.side = Some(side.into());
        self
    }

    /// For `fits`: the item, `width_mm` by `length_mm`.
    #[must_use]
    pub fn item(mut self, name: impl Into<String>, width_mm: i64, length_mm: i64) -> Self {
        self.item = Some(ItemSize {
            name: name.into(),
            width_mm,
            length_mm,
        });
        self
    }
}

// ---- the geometry -------------------------------------------------------

impl Point {
    #[must_use]
    pub const fn new(x: i64, y: i64) -> Self {
        Point { x, y }
    }
}

impl Geometry {
    /// A geometry with nothing in it.
    #[must_use]
    pub fn new() -> Self {
        Geometry::default()
    }

    /// Adds a storey above the ones already added (ground first).
    #[must_use]
    pub fn storey(mut self, storey: GeometryStorey) -> Self {
        self.storeys.push(storey);
        self
    }

    #[must_use]
    pub fn stair(mut self, stair: GeometryStair) -> Self {
        self.stairs.push(stair);
        self
    }
}

impl GeometryStorey {
    /// A storey whose floor is `elevation_mm` above the ground storey's,
    /// with `height_mm` clear from floor to ceiling.
    #[must_use]
    pub fn new(name: impl Into<String>, elevation_mm: i64, height_mm: i64) -> Self {
        GeometryStorey {
            name: name.into(),
            elevation_mm,
            height_mm,
            rooms: Vec::new(),
            voids: Vec::new(),
            openings: Vec::new(),
        }
    }

    #[must_use]
    pub fn room(mut self, room: Room) -> Self {
        self.rooms.push(room);
        self
    }

    #[must_use]
    pub fn void(mut self, void: Void) -> Self {
        self.voids.push(void);
        self
    }

    #[must_use]
    pub fn opening(mut self, opening: Opening) -> Self {
        self.openings.push(opening);
        self
    }
}

impl Room {
    /// A room with the outline `corners`, in order.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        kind: impl Into<String>,
        corners: impl IntoIterator<Item = Point>,
    ) -> Self {
        Room {
            name: name.into(),
            kind: kind.into(),
            outline: corners.into_iter().collect(),
            ceiling_mm: None,
        }
    }

    /// A rectangular room from its south-west corner `(x, y)` to its
    /// north-east corner, corners counter-clockwise from the south-west.
    #[must_use]
    pub fn rect(
        name: impl Into<String>,
        kind: impl Into<String>,
        (x0, y0): (i64, i64),
        (x1, y1): (i64, i64),
    ) -> Self {
        Room::new(name, kind, rect((x0, y0), (x1, y1)))
    }

    /// For a room under a flight: the flight's underside above the
    /// room's floor, at the room's lower edge.
    #[must_use]
    pub fn ceiling(mut self, mm: i64) -> Self {
        self.ceiling_mm = Some(mm);
        self
    }
}

/// A rectangle's corners, counter-clockwise from the south-west.
fn rect((x0, y0): (i64, i64), (x1, y1): (i64, i64)) -> [Point; 4] {
    [
        Point::new(x0, y0),
        Point::new(x1, y0),
        Point::new(x1, y1),
        Point::new(x0, y1),
    ]
}

impl Void {
    /// A hole in the floor over `room_below` (`"ground.living"`), with
    /// no balustrade.
    #[must_use]
    pub fn new(room_below: impl Into<String>, corners: impl IntoIterator<Item = Point>) -> Self {
        Void {
            open_below: room_below.into(),
            protected: None,
            outline: corners.into_iter().collect(),
        }
    }

    /// A rectangular hole from its south-west corner to its north-east
    /// corner, as [`Room::rect`].
    #[must_use]
    pub fn rect(room_below: impl Into<String>, sw: (i64, i64), ne: (i64, i64)) -> Self {
        Void::new(room_below, rect(sw, ne))
    }

    /// Its open side carries a balustrade.
    #[must_use]
    pub fn balustraded(mut self) -> Self {
        self.protected = Some(true);
        self
    }
}

impl Opening {
    /// A door joining rooms `a` and `b` (qualified names, or
    /// `"outside"`). The door with id `"entrance"` is where every route
    /// starts.
    #[must_use]
    pub fn door(
        id: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        at: Point,
        width_mm: i64,
    ) -> Self {
        Opening::between("door", id, vec![a.into(), b.into()], at, width_mm)
    }

    /// A gap (an opening with no leaf) joining rooms `a` and `b`.
    #[must_use]
    pub fn gap(
        id: impl Into<String>,
        a: impl Into<String>,
        b: impl Into<String>,
        at: Point,
        width_mm: i64,
    ) -> Self {
        Opening::between("gap", id, vec![a.into(), b.into()], at, width_mm)
    }

    /// A window in `room`, facing `side`.
    #[must_use]
    pub fn window(
        id: impl Into<String>,
        room: impl Into<String>,
        at: Point,
        width_mm: i64,
        side: impl Into<String>,
    ) -> Self {
        Opening::between("window", id, vec![room.into()], at, width_mm).facing(side)
    }

    /// The side an outside door or a window faces.
    #[must_use]
    pub fn facing(mut self, side: impl Into<String>) -> Self {
        self.faces = Some(side.into());
        self
    }

    fn between(
        kind: &str,
        id: impl Into<String>,
        between: Vec<String>,
        at: Point,
        width_mm: i64,
    ) -> Self {
        Opening {
            id: id.into(),
            kind: kind.to_owned(),
            between,
            at,
            width_mm,
            faces: None,
        }
    }
}

impl GeometryStair {
    /// A straight stair closed to the room at its foot, entered at the
    /// opening `foot_opening` (lower storey) and left at `head_opening`
    /// (upper storey), `walk_mm` long as walked.
    #[must_use]
    pub fn straight(
        name: impl Into<String>,
        foot_opening: impl Into<String>,
        head_opening: impl Into<String>,
        walk_mm: i64,
    ) -> Self {
        GeometryStair {
            name: name.into(),
            shape: "straight".to_owned(),
            open: false,
            foot_opening: foot_opening.into(),
            head_opening: head_opening.into(),
            walk_mm,
        }
    }

    /// A half-turn stair; otherwise as [`GeometryStair::straight`].
    #[must_use]
    pub fn half_turn(
        name: impl Into<String>,
        foot_opening: impl Into<String>,
        head_opening: impl Into<String>,
        walk_mm: i64,
    ) -> Self {
        GeometryStair {
            shape: "half_turn".to_owned(),
            ..GeometryStair::straight(name, foot_opening, head_opening, walk_mm)
        }
    }

    /// The flight stands open to the room at its foot.
    #[must_use]
    pub fn open_to_foot(mut self) -> Self {
        self.open = true;
        self
    }
}
