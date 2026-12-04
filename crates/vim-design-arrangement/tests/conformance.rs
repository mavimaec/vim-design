//! The conformance houses: TERRA's C# checker and this crate must give
//! the same diagnostics on every house in `conformance/terra/houses`.
//!
//! Agreement (`conformance/terra/README.md`, "The agreement rule"): for
//! every expected entry, in order, the test, verdict, code and subjects
//! are equal, and a measured value is within the entry's tolerance
//! (absent means exact). `note` and `source` are never compared.

// A test may panic: that is how it fails.
#![allow(clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use vim_design_arrangement::{Diagnostic, TestHouse, diagnostics, vocabulary};

fn houses_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/terra/houses")
}

/// Every house file, in name order.
fn house_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(houses_dir())
        .expect("the houses directory")
        .map(|e| e.expect("a directory entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files
}

fn load(path: &Path) -> (String, TestHouse) {
    let text = fs::read_to_string(path).expect("a readable house file");
    let house = TestHouse::from_json(&text)
        .unwrap_or_else(|e| panic!("{}: does not parse: {e}", path.display()));
    (text, house)
}

/// Every difference between the checker's answer and the house's
/// `expected`, as lines a reader can act on.
fn disagreements(house: &TestHouse, got: &[Diagnostic]) -> Vec<String> {
    let mut found = Vec::new();
    if got.len() != house.expected.len() {
        found.push(format!(
            "{} diagnostics, expected {}",
            got.len(),
            house.expected.len()
        ));
    }
    for (i, (want, got)) in house.expected.iter().zip(got).enumerate() {
        let at = format!("#{i} {}", want.test.as_deref().unwrap_or(&want.code));
        if want.test != got.test {
            found.push(format!("{at}: answers test {:?}", got.test));
        }
        if want.verdict != got.verdict.as_str() {
            found.push(format!(
                "{at}: verdict {}, expected {}",
                got.verdict.as_str(),
                want.verdict
            ));
        }
        if want.code != got.code {
            found.push(format!("{at}: code {}, expected {}", got.code, want.code));
        }
        if want.subjects != got.subjects {
            found.push(format!(
                "{at}: subjects {:?}, expected {:?}",
                got.subjects, want.subjects
            ));
        }
        if let Some(measured) = want.measured {
            let tolerance = want.tolerance.unwrap_or(0);
            match got.measured {
                Some(m) if (m - measured).abs() <= tolerance => {}
                other => found.push(format!(
                    "{at}: measured {other:?}, expected {measured} within {tolerance}"
                )),
            }
        }
    }
    found
}

#[test]
fn the_conformance_set_is_there() {
    assert!(
        house_files().len() >= 18,
        "the houses copied from TERRA are missing"
    );
}

#[test]
fn every_house_is_named_for_its_file_and_follows_format_0_1() {
    for path in house_files() {
        let (_, house) = load(&path);
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        assert_eq!(house.name, stem, "{}", path.display());
        assert_eq!(house.format, vocabulary::FORMAT, "{stem}");
        assert_eq!(house.arrangement.format, vocabulary::FORMAT, "{stem}");
        assert!(
            !house.expected.is_empty(),
            "{stem}: no expected diagnostics"
        );
    }
}

#[test]
fn every_house_reads_back_to_the_same_json() {
    for path in house_files() {
        let (text, house) = load(&path);
        let original: serde_json::Value = serde_json::from_str(&text).expect("json");
        let again = serde_json::to_value(&house).expect("a house serializes");
        assert_eq!(
            original,
            again,
            "{}: the record drops or changes a member",
            path.display()
        );
    }
}

#[test]
fn the_checker_agrees_with_every_house() {
    let files = house_files();
    let mut failures = Vec::new();
    let mut disagreeing = 0;
    for path in &files {
        let (_, house) = load(path);
        let got = diagnostics(&house.arrangement, &house.geometry);
        let found = disagreements(&house, &got);
        if !found.is_empty() {
            disagreeing += 1;
        }
        failures.extend(found.into_iter().map(|d| format!("{}: {d}", house.name)));
    }
    assert!(
        failures.is_empty(),
        "{disagreeing} of {} houses disagree:\n{}",
        files.len(),
        failures.join("\n")
    );
    println!(
        "conformance: {} of {} houses agree",
        files.len(),
        files.len()
    );
}

#[test]
fn a_changed_expectation_is_a_disagreement() {
    let path = houses_dir().join("family-house.json");
    let (_, mut house) = load(&path);
    let got = diagnostics(&house.arrangement, &house.geometry);
    assert!(disagreements(&house, &got).is_empty());

    let first = house.expected.first_mut().expect("an expected entry");
    first.code = "reachable.missed".to_owned();
    first.subjects.pop();
    assert_eq!(disagreements(&house, &got).len(), 2);
}
