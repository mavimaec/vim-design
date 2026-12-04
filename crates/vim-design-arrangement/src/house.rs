//! A conformance house: an arrangement, a small geometry model of its
//! own, and the diagnostics a checker must give on it.
//!
//! The geometry model is not anyone's document. It is the smallest set
//! of facts the checks read, so that a house means the same thing to
//! the C# checker and to this one. Lengths are integer mm, points are in
//! the house's frame (x east, y north).

use serde::{Deserialize, Serialize};

use crate::record::Arrangement;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestHouse {
    /// `"0.1"`.
    pub format: String,
    /// Equal to the file name without `.json`.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Where the expected values come from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub arrangement: Arrangement,
    pub geometry: Geometry,
    /// One entry per test in the arrangement's test order, then the
    /// structural findings, then the stair sides.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expected: Vec<Expected>,
}

impl TestHouse {
    /// Reads a house from its JSON text.
    pub fn from_json(text: &str) -> serde_json::Result<Self> {
        serde_json::from_str(text)
    }
}

/// One diagnostic a checker must give.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// The test it answers; absent for a structural finding or a stair
    /// side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test: Option<String>,
    /// `"pass"` or `"fail"`.
    pub verdict: String,
    pub code: String,
    /// Sorted ordinally (byte order).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<String>,
    /// The measured value in the function's unit, when it measures one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measured: Option<i64>,
    /// How far a measured value may differ and still agree; absent
    /// means exact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<i64>,
    /// For readers; never compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    /// Ground first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub storeys: Vec<GeometryStorey>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stairs: Vec<GeometryStair>,
    /// Listed by a house; no check reads them in 0.1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub beams: Vec<Beam>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryStorey {
    pub name: String,
    /// Top of this storey's floor above the ground storey's.
    pub elevation_mm: i64,
    /// Clear height from floor to ceiling.
    pub height_mm: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rooms: Vec<Room>,
    /// An `open_below` part: no floor, a void over the room below.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub voids: Vec<Void>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub openings: Vec<Opening>,
}

/// A room: a closed polygon, corners in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Room {
    pub name: String,
    /// A room kind, or `"stair"` / `"stair_well"` for a stair's part.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<Point>,
    /// For a room under a flight: the flight's underside above the
    /// room's floor, at the room's lower edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ceiling_mm: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Void {
    /// The room below it, `"ground.living"`.
    pub open_below: String,
    /// True when its open side carries a balustrade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protected: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<Point>,
}

/// A door, a window or a gap (no leaf).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opening {
    pub id: String,
    /// `"door"`, `"window"` or `"gap"`.
    pub kind: String,
    /// The rooms it joins, qualified (`"ground.hall"`); `"outside"`
    /// stands for the outside. A window names only its room.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub between: Vec<String>,
    pub at: Point,
    pub width_mm: i64,
    /// For a window or an outside door: the side it faces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faces: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryStair {
    pub name: String,
    /// `"straight"` or `"half_turn"`.
    pub shape: String,
    /// True when the flight stands open to the room at its foot.
    pub open: bool,
    /// The foot's opening id, on the lower storey.
    pub foot_opening: String,
    /// The head's opening id, on the upper storey.
    pub head_opening: String,
    /// The stair at its walking length.
    pub walk_mm: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beam {
    pub name: String,
    pub storey: String,
    pub from: Point,
    pub to: Point,
}
