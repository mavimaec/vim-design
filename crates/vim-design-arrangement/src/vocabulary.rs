//! The closed, versioned word lists of format 0.1 that are not room
//! kinds (room kinds are an extendable list and are not checked here).

/// The format this crate reads.
pub const FORMAT: &str = "0.1";

pub const ROOM: &str = "room";
pub const SPLIT: &str = "split";
pub const OUTSIDE: &str = "outside";
pub const STAIR: &str = "stair";
pub const OPEN_BELOW: &str = "open_below";
pub const WRAP: &str = "wrap";

/// The kinds of a split-tree node.
pub const PART_KINDS: [&str; 6] = [ROOM, SPLIT, OUTSIDE, STAIR, OPEN_BELOW, WRAP];

/// The order of a split's parts. Order carries meaning.
pub const ORDERS: [&str; 4] = [
    "west_to_east",
    "east_to_west",
    "south_to_north",
    "north_to_south",
];

/// The side tokens: a site side, a stair's wall, a window's facing.
pub const SIDES: [&str; 4] = ["north", "east", "south", "west"];

/// The most split levels a storey's tree may have (format 0.1 §2).
pub const MAX_SPLIT_DEPTH: usize = 3;

/// Required relations: kept, or the tool refuses.
pub const REQUIRED_RELATIONS: [&str; 5] = [
    "entrance",
    "opens_into",
    "open_to",
    "faces",
    "shares_wet_wall",
];

/// The operators a measured test may use. A test with no operator
/// reads as `>=`.
pub const OPS: [&str; 5] = ["<=", "<", ">=", ">", "=="];

/// Scored relations: preferences.
pub const SCORED_RELATIONS: [&str; 2] = ["near", "over"];

/// The closed list of test functions (format 0.1 §5). `windows_face`
/// is `windows(...).face`; `protected_way_out` is the test for upper
/// rooms whose route crosses an open void. `fall`, `depth` and
/// `distance` are on the list but have no check yet: they answer
/// `<function>.unsupported`.
pub const TEST_FUNCTIONS: [&str; 12] = [
    "reachable",
    "area",
    "width",
    "fits",
    "windows_face",
    "walk",
    "supported",
    "fall",
    "depth",
    "distance",
    "clear_height",
    "protected_way_out",
];

/// True when `side` is one of [`SIDES`].
pub fn is_side(side: &str) -> bool {
    SIDES.contains(&side)
}
