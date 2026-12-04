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
//! Everything here is a pure function of its input. Nothing panics: a
//! malformed house is a parse error, and a name that points at nothing
//! is an `.unresolved` diagnostic.

pub mod check;
pub mod geometry;
pub mod house;
pub mod record;
pub mod vocabulary;

pub use check::{Diagnostic, Verdict, diagnostics, run_test, run_tests, stair_sides, structure};
pub use house::{Expected, Geometry, TestHouse};
pub use record::Arrangement;
