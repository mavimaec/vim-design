//! The arrangement record: names, order, targets, relations and tests,
//! with no coordinate anywhere.
//!
//! JSON members are snake_case, an empty list is left out, and an absent
//! optional member is left out rather than written as `null`.

use serde::{Deserialize, Serialize};

/// The arrangement of one building.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arrangement {
    /// The format this record follows, `"0.1"`.
    pub format: String,
    /// Bumped by one on every applied command. A command carries the
    /// version it was written against; a stale one is never applied.
    pub version: i32,
    pub site: Site,
    /// Ground first. A storey's name is how the rest of the record
    /// refers to it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub storeys: Vec<Storey>,
    /// A stair is declared once, with both ends, and appears in both
    /// trees.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stairs: Vec<Stair>,
    /// Required and scored relations, in the order written.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<Relation>,
    /// The tests beside the arrangement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<Test>,
}

impl Arrangement {
    /// Reads an arrangement from its JSON text.
    pub fn from_json(text: &str) -> serde_json::Result<Self> {
        serde_json::from_str(text)
    }
}

/// The plot's sides as compass directions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    /// Selects the rule set, `"UA"` or `"CA"`.
    pub country: String,
    /// A side token.
    pub street: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub septic: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Storey {
    /// `"ground"`, `"upper"`: the name references use.
    pub name: String,
    pub plan: Part,
}

/// One node of a storey's split tree. A `room` carries `room`, a
/// `split` its `order` and `parts`, a `stair` or an `open_below` its
/// `ref` (a stair's name, or the room below: `"ground.living"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// One of [`crate::vocabulary::PART_KINDS`].
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<RoomSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
}

impl Part {
    /// This node and every node under it, depth first, in order.
    pub fn walk(&self) -> Vec<&Part> {
        let mut found = vec![self];
        for part in &self.parts {
            found.extend(part.walk());
        }
        found
    }

    /// The names of the rooms in this tree, in order.
    pub fn room_names(&self) -> Vec<&str> {
        self.walk()
            .into_iter()
            .filter_map(|p| p.room.as_ref().map(|r| r.name.as_str()))
            .collect()
    }
}

/// `Kind(name, target)`: `Bedroom(bed_1, 14m2)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoomSpec {
    /// From the rooms package's extendable list of kinds.
    pub kind: String,
    /// The room's identity on its storey, never its place in the tree.
    pub name: String,
    /// The target area in mm² (14 m² is 14 000 000). A preference,
    /// never a limit; a hall or a landing takes none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_mm2: Option<i64>,
    /// The stair whose flight this room sits under, when nothing is
    /// open below it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under_flight: Option<String>,
}

/// `Stair { foot: ground.hall, head: upper.landing }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stair {
    pub name: String,
    /// A room reference, `"ground.hall"`.
    pub foot: String,
    pub head: String,
    /// The side of the storey the stair stands along, when the part
    /// order does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
}

/// `faces([ground.living], west)`: kind `faces`, subjects
/// `[ground.living]`, side `west`. A subject is a room reference, a
/// stair's name, or a site side (`"site.septic"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<String>,
    /// A side token or a site reference (`"site.street"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
}

/// One `expect(...)`: a function from the closed list over subjects, an
/// operator and a limit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Test {
    /// Names the test for a diagnostic: `"t1"`.
    pub id: String,
    /// One of [`crate::vocabulary::TEST_FUNCTIONS`].
    pub function: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subjects: Vec<String>,
    /// `">="` or `"<="` for a measured function.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// The limit in the function's unit: mm, or mm² for `area`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// For `windows_face`: the side the windows must face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    /// For `fits`: the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<ItemSize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSize {
    pub name: String,
    pub width_mm: i64,
    pub length_mm: i64,
}
