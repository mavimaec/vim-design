//! The builder writes the same records the JSON reader reads: a
//! conformance house written in Rust equals the house read from its
//! file.

// A test may panic: that is how it fails.
#![allow(clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::Path;

use vim_design_arrangement::builder::M2;
use vim_design_arrangement::house::{
    Geometry, GeometryStair, GeometryStorey, Opening, Point, Room, Void,
};
use vim_design_arrangement::record::{Arrangement, Part, Relation, Stair, Test};
use vim_design_arrangement::{TestHouse, diagnostics};

fn north_stair_house() -> TestHouse {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("conformance/terra/houses/north-stair-house.json");
    let text = fs::read_to_string(path).expect("the house file");
    TestHouse::from_json(&text).expect("a house")
}

fn column(parts: impl IntoIterator<Item = Part>) -> Part {
    Part::split("south_to_north", parts)
}

#[test]
fn a_house_built_in_rust_equals_the_same_house_read_from_json() {
    let arrangement = Arrangement::new("UA", "south")
        .septic("east")
        .storey(
            "ground",
            Part::split(
                "west_to_east",
                [
                    column([Part::room("living", "living").target(40 * M2)]),
                    column([Part::room("hall", "hall")]),
                    column([
                        Part::room("kitchen", "kitchen").target(9 * M2),
                        Part::room("utility", "utility").target(9 * M2),
                        Part::stair("stair"),
                    ]),
                ],
            ),
        )
        .storey(
            "upper",
            Part::split(
                "west_to_east",
                [
                    column([Part::open_below("ground.living")]),
                    column([Part::room("landing", "landing")]),
                    column([
                        Part::room("bedroom", "bed_1").target(9 * M2),
                        Part::room("bedroom", "bed_2").target(9 * M2),
                        Part::stair("stair"),
                    ]),
                ],
            ),
        )
        .stair(Stair::new("stair", "ground.hall", "upper.landing").along("north"))
        .relation(Relation::new("entrance", ["ground.hall"]).toward("site.street"))
        .relation(Relation::new("open_to", ["upper.landing", "ground.living"]))
        .relation(Relation::new(
            "opens_into",
            ["ground.kitchen", "ground.utility"],
        ))
        .relation(Relation::new("faces", ["ground.living"]).toward("south"))
        .test(Test::new("t1", "reachable", ["entrance", "all_rooms"]));

    let ground = GeometryStorey::new("ground", 0, 2700)
        .room(Room::rect("living", "living", (0, 0), (5000, 9000)))
        .room(Room::rect("hall", "hall", (5000, 0), (6200, 9000)))
        .room(Room::rect("kitchen", "kitchen", (6200, 0), (9200, 3000)))
        .room(Room::rect("stair", "stair", (6200, 6000), (9200, 9000)))
        .room(Room::rect("utility", "utility", (6200, 3000), (9200, 6000)))
        .opening(
            Opening::door(
                "entrance",
                "ground.hall",
                "outside",
                Point::new(5600, 0),
                1000,
            )
            .facing("south"),
        )
        .opening(Opening::door(
            "d_living",
            "ground.hall",
            "ground.living",
            Point::new(5000, 4500),
            900,
        ))
        .opening(Opening::door(
            "d_kitchen",
            "ground.hall",
            "ground.kitchen",
            Point::new(6200, 1500),
            900,
        ))
        .opening(Opening::door(
            "foot",
            "ground.hall",
            "ground.stair",
            Point::new(6200, 7500),
            900,
        ))
        .opening(Opening::door(
            "d_utility",
            "ground.hall",
            "ground.utility",
            Point::new(6200, 4500),
            900,
        ))
        .opening(Opening::window(
            "w_living",
            "ground.living",
            Point::new(2500, 0),
            2000,
            "south",
        ));
    let upper = GeometryStorey::new("upper", 3000, 2700)
        .room(Room::rect("landing", "landing", (5000, 0), (6200, 9000)))
        .room(Room::rect("bed_1", "bedroom", (6200, 0), (9200, 3000)))
        .room(Room::rect(
            "stair",
            "stair_well",
            (6200, 6000),
            (9200, 9000),
        ))
        .room(Room::rect("bed_2", "bedroom", (6200, 3000), (9200, 6000)))
        .void(Void::rect("ground.living", (0, 0), (5000, 9000)).balustraded())
        .opening(Opening::gap(
            "head",
            "upper.stair",
            "upper.landing",
            Point::new(6200, 7500),
            900,
        ))
        .opening(Opening::door(
            "d_bed_1",
            "upper.landing",
            "upper.bed_1",
            Point::new(6200, 1500),
            900,
        ))
        .opening(Opening::door(
            "d_bed_2",
            "upper.landing",
            "upper.bed_2",
            Point::new(6200, 4500),
            900,
        ))
        .opening(Opening {
            // a gap onto the void names only the landing
            between: vec!["upper.landing".to_owned()],
            ..Opening::gap("g_landing_void", "", "", Point::new(5000, 4500), 9000)
        });
    let geometry = Geometry::new()
        .storey(ground)
        .storey(upper)
        .stair(GeometryStair::straight("stair", "foot", "head", 5200));

    let house = north_stair_house();
    assert_eq!(arrangement, house.arrangement);
    assert_eq!(geometry, house.geometry);
    assert_eq!(
        diagnostics(&arrangement, &geometry).len(),
        house.expected.len()
    );
}

#[test]
fn the_named_constructors_set_only_their_own_members() {
    let test = Test::new("t", "fits", ["ground.bed"]).item("bed", 1600, 2000);
    assert_eq!(test.op, None);
    assert_eq!(test.item.as_ref().map(|i| i.width_mm), Some(1600));

    let stair = GeometryStair::half_turn("s", "f", "h", 6000).open_to_foot();
    assert_eq!(stair.shape, "half_turn");
    assert!(stair.open);

    // a target or an under-flight on a part that is not a room is ignored
    let split = Part::split("west_to_east", [])
        .target(9 * M2)
        .under_flight("s");
    assert_eq!(split.room, None);
    assert_eq!(
        Part::room("bath", "bath")
            .under_flight("s")
            .room
            .and_then(|r| r.under_flight),
        Some("s".to_owned())
    );
}

#[test]
fn at_most_facing_and_ceiling_set_their_own_members() {
    let walk = Test::new("t", "walk", ["ground.hall", "ground.bath"]).at_most(10_000);
    assert_eq!(walk.op.as_deref(), Some("<="));
    assert_eq!(walk.limit, Some(10_000));

    let sun = Test::new("t", "windows_face", ["ground.living"]).facing("south");
    assert_eq!(sun.side.as_deref(), Some("south"));
    assert_eq!((sun.op, sun.limit), (None, None));

    let under = Room::rect("store", "storage", (0, 0), (1000, 2000)).ceiling(1400);
    assert_eq!(under.ceiling_mm, Some(1400));
}
