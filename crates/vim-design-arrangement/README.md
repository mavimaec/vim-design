# vim-design-arrangement

TERRA's arrangement record (format 0.1) and its checks, ported from TERRA's C# engine.

An **arrangement** says what a house is meant to be, with no coordinate anywhere: each storey is a split tree
of named rooms (`west_to_east`, `south_to_north`, ...), a stair is declared once with its foot and head
rooms, and tests sit beside it: `area(upper.bed_1) >= 14 m²`, `walk(entrance, ground.kitchen) <= 10 m`,
`reachable(entrance, all_rooms)`. The checks answer each test against a small geometry model (room
outlines, openings, voids, stairs, in integer mm) with a stable code such as `width.missed` and, where the
test measures one room, the measured value. They are pure functions: same input, same answer, no panic.

## In Rust

```rust
use vim_design_arrangement::builder::M2;
use vim_design_arrangement::house::{Geometry, GeometryStorey, Opening, Point, Room};
use vim_design_arrangement::record::{Arrangement, Part, Test};
use vim_design_arrangement::diagnostics;

let arrangement = Arrangement::new("UA", "south")
    .storey(
        "ground",
        Part::split("west_to_east", [Part::room("hall", "hall"), Part::room("living", "living")]),
    )
    .test(Test::new("t1", "area", ["ground.living"]).at_least(20 * M2))
    .test(Test::new("t2", "width", ["ground.hall"]).at_least(1200));

let geometry = Geometry::new().storey(
    GeometryStorey::new("ground", 0, 2700)
        .room(Room::rect("hall", "hall", (0, 0), (1000, 5000)))
        .room(Room::rect("living", "living", (1000, 0), (6000, 5000)))
        .opening(Opening::door("entrance", "ground.hall", "outside", Point::new(500, 0), 1000)),
);

for d in diagnostics(&arrangement, &geometry) {
    println!("{d}");
}
// pass t1 area.met [ground.living] measured 25000000
// fail t2 width.missed [ground.hall] measured 1000
```

The same records read from JSON with `Arrangement::from_json` and `TestHouse::from_json`; the builder and
the reader produce equal values (`tests/builder.rs` writes one conformance house in Rust and compares).
This snippet runs as a doctest, and the crate root's rustdoc carries a longer one.

## Run it

```sh
cargo run -p vim-design-arrangement --example house_report             # a two-storey house written in Rust
cargo run -p vim-design-arrangement --example conformance_house        # one conformance house, got vs expected
cargo run -p vim-design-arrangement --example conformance_house -- all # every house, one line each
cargo run -p vim-design-arrangement --example render_plan -- builtin plan.svg
cargo run -p vim-design-arrangement --example render_plan -- under-flight-house plan.svg
cargo test -p vim-design-arrangement                                   # unit, builder, conformance, doctests
```

`house_report` (`examples/house_report.rs`; two of its tests are written to miss):

```text
A two-storey house, written in Rust

  PASS  t1  reachable     all 9 rooms
  PASS  t2  area          upper.bed_1      25.00 m²  >= 14.00 m²
  FAIL  t3  area          upper.bed_2      15.00 m²  >= 16.00 m²
  PASS  t4  width         ground.hall        1.20 m  >= 1.10 m
  PASS  t5  fits          upper.bed_2                double bed 1600x2000 mm
  FAIL  t6  windows_face  upper.bed_2                facing south
  PASS  t7  walk          ground.kitchen     2.09 m  <= 10.00 m
  PASS  t8  walk          upper.bed_2       12.53 m  <= 15.00 m
  PASS  t9  clear_height  ground.living      2.70 m  >= 2.40 m
  PASS  --  stair_side.met  stair

8 of 10 answers pass, 2 fail.
```

`conformance_house` (default `missed-tests-house`):

```text
missed-tests-house
The three plain measures that no other house misses: an area under its limit,
an item that does not fit, a walk longer than its limit.

  ok   t1  fail area.missed              ground.kitchen  = 9000000
  ok   t2  fail fits.missed              ground.kitchen
  ok   t3  fail walk.missed              ground.kitchen  = 1616

3 of 3 diagnostics agree with the house's expected ones.
```

`render_plan -- builtin` draws the same two-storey house, one storey per panel, failing tests numbered on
the rooms they name (the SVG is written by hand and follows light or dark mode):

![The two-storey house of house_report, drawn by render_plan](docs/two-storey-house.svg)

## The conformance set: one spec, two implementations

`conformance/terra/houses/` holds 22 houses, copied unchanged from TERRA (`ORIGIN.md` names the commit).
Each is one JSON file: an arrangement, a geometry model of its own, and the diagnostics any checker must
give on it. The houses are the shared, implementation-neutral spec: TERRA's C# checker and this crate read
the same files and must agree on every entry (the same verdict, code and subjects in the same order, and a
measured value within the entry's tolerance; `conformance/terra/README.md`, "The agreement rule"). Every
diagnostic code that can occur is pinned by at least one house. So a change to the checks lands as a house first, both
implementations are made to pass it, and neither one is the other's reference: when they disagree, the house
(derived by hand from its geometry) decides, and a house is never edited to fit a checker.
`tests/conformance.rs` runs the rule; `conformance_house -- all` shows it house by house.

## Next to vim-design's own model (an open question)

The geometry model here is a stand-in, the smallest set of facts the checks read. vim-design's document
already has most of them: a `Level` is a storey (`elevation_m`, `is_building_story`), a `Room` on the
level's plane is a room outline, and a `RoomLayout`'s `RoomOpening`s (door, window; edge, offset, width)
are the openings. A one-way adapter from a vim-design document to `house::Geometry` (metres to mm,
edge-anchored openings to points) would let these checks run on a model drawn in the app, with the
arrangement kept beside the document rather than in it. What has no counterpart yet: a room's kind
(`bedroom`, `hall`), stairs (parked in AUTHORING §6 as multi-level elements), and voids over a room below.
Is that the direction you would take, and where should the kinds and the stair live?

## Units and scope

Units are TERRA's, not the library's: integer millimetres (mm² for areas), x east, y north. The crate does
not touch vim-design's document, kernel or command system; it depends on `serde` and `serde_json` only, and
keeps vim-design-lib's never-crash clippy lints. `src/record.rs` is the record, `src/house.rs` a conformance
house, `src/check.rs` the checks, `src/geometry.rs` integer plane geometry, `src/builder.rs` the
constructors.
