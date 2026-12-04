//! TERRA's arrangement record (format 0.1) and its checks.
//!
//! An arrangement says what a building is meant to be in names, order,
//! target sizes and relations, with no coordinate anywhere: each storey
//! is a split tree of rooms, stairs are declared once with both ends,
//! and tests (`expect(...)`) sit beside it. The checks answer those
//! tests against a small geometry model (rooms as integer-mm outlines,
//! openings, voids, stairs) and report stable codes such as
//! `width.missed`, never sentences.
//!
//! This crate is a port of TERRA's C# implementation of the record and
//! its checker. Both read the same conformance houses, copied unchanged
//! into `conformance/terra/`, and
//! must give the same diagnostics on them: the same verdict, code and
//! subjects, and a measured value within the house's tolerance. The
//! conventions the expected values follow are in
//! `conformance/terra/README.md`.
//!
//! Units are TERRA's, not the library's: integer millimetres (mm² for
//! areas), x east and y north. Closed sets (sides, part kinds, test
//! functions) stay strings, as in the C# record, so that a token outside
//! the vocabulary still parses and the structural check can name it.
//!
//! A reader accepts JSON members it does not know, as the C# reader
//! does, so a newer file still loads; the conformance test checks that
//! every member of every house is read back.
//!
//! # An arrangement in Rust
//!
//! A one-storey house: a hall and a living room side by side, two tests
//! beside them, and the small geometry the checks measure. The checks
//! answer each test with a [`Diagnostic`]:
//!
//! ```
//! use vim_design_arrangement::builder::M2;
//! use vim_design_arrangement::house::{Geometry, GeometryStorey, Opening, Point, Room};
//! use vim_design_arrangement::record::{Arrangement, Part, Test};
//! use vim_design_arrangement::{Verdict, diagnostics};
//!
//! // What the house is meant to be: names, order, targets, tests.
//! let arrangement = Arrangement::new("UA", "south")
//!     .storey(
//!         "ground",
//!         Part::split(
//!             "west_to_east",
//!             [
//!                 Part::room("hall", "hall"),
//!                 Part::room("living", "living").target(24 * M2),
//!             ],
//!         ),
//!     )
//!     .test(Test::new("t1", "area", ["ground.living"]).at_least(20 * M2))
//!     .test(Test::new("t2", "width", ["ground.hall"]).at_least(1200));
//!
//! // Where it stands: integer mm, x east, y north.
//! let geometry = Geometry::new().storey(
//!     GeometryStorey::new("ground", 0, 2700)
//!         .room(Room::rect("hall", "hall", (0, 0), (1000, 5000)))
//!         .room(Room::rect("living", "living", (1000, 0), (6000, 5000)))
//!         .opening(
//!             Opening::door("entrance", "ground.hall", "outside", Point::new(500, 0), 1000)
//!                 .facing("south"),
//!         )
//!         .opening(Opening::door(
//!             "d_living",
//!             "ground.hall",
//!             "ground.living",
//!             Point::new(1000, 2500),
//!             900,
//!         )),
//! );
//!
//! let found = diagnostics(&arrangement, &geometry);
//! let lines: Vec<String> = found.iter().map(ToString::to_string).collect();
//! assert_eq!(
//!     lines,
//!     [
//!         "pass t1 area.met [ground.living] measured 25000000",
//!         "fail t2 width.missed [ground.hall] measured 1000",
//!     ]
//! );
//! assert!(found.iter().any(|d| d.verdict == Verdict::Fail));
//! ```
//!
//! The same record reads from JSON with [`Arrangement::from_json`], and a
//! conformance house (arrangement, geometry and the diagnostics it must
//! give) with [`TestHouse::from_json`]. `examples/` has a two-storey house
//! with a report, a conformance house read beside its expected
//! diagnostics, and a plan drawn as SVG.
//!
//! Everything here is a pure function of its input. Nothing panics: a
//! malformed house is a parse error, and a name that points at nothing
//! is an `.unresolved` diagnostic.

pub mod builder;
pub mod check;
pub mod geometry;
pub mod house;
pub mod record;
pub mod vocabulary;

pub use check::{Diagnostic, Verdict, diagnostics, run_test, run_tests, stair_sides, structure};
pub use house::{Expected, Geometry, TestHouse};
pub use record::Arrangement;

/// The README's Rust snippet, compiled and run as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
