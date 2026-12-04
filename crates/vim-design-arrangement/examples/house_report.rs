//! A two-storey house written in Rust, checked, and reported.
//!
//! ```sh
//! cargo run -p vim-design-arrangement --example house_report
//! ```
//!
//! The arrangement says what the house is meant to be (rooms in split
//! trees, a stair, targets, tests); the geometry is the small model the
//! checks measure (integer mm, x east, y north). Two tests are written to
//! miss, so the report shows both kinds of answer.

use vim_design_arrangement::builder::M2;
use vim_design_arrangement::house::{
    Geometry, GeometryStair, GeometryStorey, Opening, Point, Room,
};
use vim_design_arrangement::record::{Arrangement, Part, Relation, Stair, Test};
use vim_design_arrangement::{Diagnostic, Verdict, diagnostics};

/// The house: a living room, a hall, a kitchen and the stair below; two
/// bedrooms, a landing and a bath above.
pub fn house() -> (Arrangement, Geometry) {
    let column = |parts: Vec<Part>| Part::split("south_to_north", parts);

    let arrangement = Arrangement::new("UA", "south")
        .storey(
            "ground",
            Part::split(
                "west_to_east",
                [
                    Part::room("living", "living").target(32 * M2),
                    Part::room("hall", "hall"),
                    column(vec![
                        Part::room("kitchen", "kitchen").target(10 * M2),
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
                    column(vec![
                        Part::room("bedroom", "bed_1").target(16 * M2),
                        Part::room("bedroom", "bed_2").target(14 * M2),
                    ]),
                    Part::room("landing", "landing"),
                    column(vec![
                        Part::room("bath", "bath").target(8 * M2),
                        Part::stair("stair"),
                    ]),
                ],
            ),
        )
        .stair(Stair::new("stair", "ground.hall", "upper.landing").along("east"))
        .relation(Relation::new("entrance", ["ground.hall"]).toward("site.street"))
        .relation(Relation::new("faces", ["upper.bed_1", "upper.bed_2"]).toward("south"))
        .test(Test::new("t1", "reachable", ["entrance", "all_rooms"]))
        .test(Test::new("t2", "area", ["upper.bed_1"]).at_least(14 * M2))
        .test(Test::new("t3", "area", ["upper.bed_2"]).at_least(16 * M2))
        .test(Test::new("t4", "width", ["ground.hall"]).at_least(1100))
        .test(Test::new("t5", "fits", ["upper.bed_2"]).item("double bed", 1600, 2000))
        .test(Test::new("t6", "windows_face", ["upper.bed_1", "upper.bed_2"]).facing("south"))
        .test(Test::new("t7", "walk", ["entrance", "ground.kitchen"]).at_most(10_000))
        .test(Test::new("t8", "walk", ["entrance", "upper.bed_2"]).at_most(15_000))
        .test(Test::new("t9", "clear_height", ["ground.living"]).at_least(2400));

    let ground = GeometryStorey::new("ground", 0, 2700)
        .room(Room::rect("living", "living", (0, 0), (5000, 8000)))
        .room(Room::rect("hall", "hall", (5000, 0), (6200, 8000)))
        .room(Room::rect("kitchen", "kitchen", (6200, 0), (9000, 4000)))
        .room(Room::rect("stair", "stair", (6200, 4000), (9000, 8000)))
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
        .opening(door("d_living", "ground.hall", "ground.living", 5000, 4000))
        .opening(door(
            "d_kitchen",
            "ground.hall",
            "ground.kitchen",
            6200,
            2000,
        ))
        .opening(door("foot", "ground.hall", "ground.stair", 6200, 6000))
        .opening(Opening::window(
            "w_living",
            "ground.living",
            Point::new(2500, 0),
            2400,
            "south",
        ))
        .opening(Opening::window(
            "w_kitchen",
            "ground.kitchen",
            Point::new(9000, 2000),
            1200,
            "east",
        ));

    let upper = GeometryStorey::new("upper", 3000, 2600)
        .room(Room::rect("bed_1", "bedroom", (0, 0), (5000, 5000)))
        .room(Room::rect("bed_2", "bedroom", (0, 5000), (5000, 8000)))
        .room(Room::rect("landing", "landing", (5000, 0), (6200, 8000)))
        .room(Room::rect("bath", "bath", (6200, 0), (9000, 4000)))
        .room(Room::rect(
            "stair",
            "stair_well",
            (6200, 4000),
            (9000, 8000),
        ))
        .opening(Opening::gap(
            "head",
            "upper.stair",
            "upper.landing",
            Point::new(6200, 6000),
            900,
        ))
        .opening(door("d_bed_1", "upper.landing", "upper.bed_1", 5000, 2500))
        .opening(door("d_bed_2", "upper.landing", "upper.bed_2", 5000, 6500))
        .opening(door("d_bath", "upper.landing", "upper.bath", 6200, 2000))
        .opening(Opening::window(
            "w_bed_1",
            "upper.bed_1",
            Point::new(2500, 0),
            1800,
            "south",
        ))
        .opening(Opening::window(
            "w_bed_2",
            "upper.bed_2",
            Point::new(0, 6500),
            1500,
            "west",
        ))
        .opening(Opening::window(
            "w_bath",
            "upper.bath",
            Point::new(9000, 2000),
            600,
            "east",
        ));

    let geometry = Geometry::new()
        .storey(ground)
        .storey(upper)
        .stair(GeometryStair::straight("stair", "foot", "head", 5200));

    (arrangement, geometry)
}

/// An inside door, 900 mm wide.
fn door(id: &str, a: &str, b: &str, x: i64, y: i64) -> Opening {
    Opening::door(id, a, b, Point::new(x, y), 900)
}

fn main() {
    let (arrangement, geometry) = house();
    let found = diagnostics(&arrangement, &geometry);

    println!("A two-storey house, written in Rust\n");
    for d in &found {
        let test = d
            .test
            .as_deref()
            .and_then(|id| arrangement.tests.iter().find(|t| t.id == id));
        println!("  {}", line(d, test));
    }

    let failed = found.iter().filter(|d| d.verdict == Verdict::Fail).count();
    println!(
        "\n{} of {} answers pass, {failed} fail.",
        found.len() - failed,
        found.len()
    );
}

/// One line of the report: the mark, the test, what was asked and what
/// the house measured.
fn line(d: &Diagnostic, test: Option<&Test>) -> String {
    let mark = match d.verdict {
        Verdict::Pass => "PASS",
        Verdict::Fail => "FAIL",
    };
    let Some(test) = test else {
        // a structural finding or a stair side
        return format!("{mark}  --  {}  {}", d.code, d.subjects.join(", "));
    };
    let asked = match (&test.op, test.limit, &test.side, &test.item) {
        (Some(op), Some(limit), _, _) => format!("{op} {}", amount(&test.function, limit)),
        (_, _, Some(side), _) => format!("facing {side}"),
        (_, _, _, Some(item)) => format!("{} {}x{} mm", item.name, item.width_mm, item.length_mm),
        _ => String::new(),
    };
    let what = match test.function.as_str() {
        // a pass lists every room reached; say how many
        "reachable" if d.verdict == Verdict::Pass => format!("all {} rooms", d.subjects.len()),
        _ => d.subjects.join(", "),
    };
    let measured = d
        .measured
        .map(|m| amount(&test.function, m))
        .unwrap_or_default();
    let line = format!(
        "{mark}  {:<3} {:<13} {what:<15} {measured:>9}  {asked}",
        test.id, test.function
    );
    line.trim_end().to_owned()
}

/// A value in its function's unit, for a reader: m² for an area, m for
/// a length.
fn amount(function: &str, value: i64) -> String {
    if function == "area" {
        format!("{:.2} m²", value as f64 / M2 as f64)
    } else {
        format!("{:.2} m", value as f64 / 1000.0)
    }
}
