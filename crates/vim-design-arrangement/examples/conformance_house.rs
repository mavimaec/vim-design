//! Reads a conformance house and prints this checker's diagnostics next
//! to the ones the house expects.
//!
//! ```sh
//! cargo run -p vim-design-arrangement --example conformance_house                     # missed-tests-house
//! cargo run -p vim-design-arrangement --example conformance_house -- under-flight-house
//! cargo run -p vim-design-arrangement --example conformance_house -- path/to/house.json
//! cargo run -p vim-design-arrangement --example conformance_house -- all
//! ```
//!
//! A house is one JSON file: an arrangement, a small geometry of its
//! own, and the diagnostics any checker must give on it. Agreement is
//! the houses' rule (`conformance/terra/README.md`): the same verdict,
//! code and subjects, in order, and a measured value within the entry's
//! tolerance.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use vim_design_arrangement::{Diagnostic, Expected, TestHouse, diagnostics};

fn houses_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/terra/houses")
}

fn main() -> Result<(), Box<dyn Error>> {
    let wanted = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "missed-tests-house".to_owned());
    if wanted == "all" {
        return summary();
    }
    let path = if wanted.ends_with(".json") {
        PathBuf::from(&wanted)
    } else {
        houses_dir().join(format!("{wanted}.json"))
    };
    let house = TestHouse::from_json(&fs::read_to_string(&path)?)?;
    let got = diagnostics(&house.arrangement, &house.geometry);

    println!("{}", house.name);
    if let Some(description) = &house.description {
        println!("{}", wrap(description, 78, ""));
    }
    println!();

    let mut agreeing = 0;
    let rows = got.len().max(house.expected.len());
    for i in 0..rows {
        let (g, want) = (got.get(i), house.expected.get(i));
        let agrees = matches!((g, want), (Some(g), Some(w)) if agree(g, w));
        if agrees {
            agreeing += 1;
        }
        let mark = if agrees { "ok  " } else { "DIFF" };
        match (g, want) {
            (Some(g), _) if agrees => println!("  {mark} {}", shown(g, 41)),
            (g, w) => {
                let got = g.map_or_else(|| "(nothing)".to_owned(), |g| shown(g, 41));
                let want = w.map_or_else(|| "(nothing)".to_owned(), |w| expected(w, 50));
                println!("  {mark} {got}\n       expected {want}");
            }
        }
    }
    println!(
        "\n{agreeing} of {rows} diagnostics agree with the house's expected ones{}",
        if agreeing == rows { "." } else { ": DISAGREES" }
    );
    Ok(())
}

/// One line per house in the set.
fn summary() -> Result<(), Box<dyn Error>> {
    let mut files: Vec<PathBuf> = fs::read_dir(houses_dir())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut agreeing = 0;
    for path in &files {
        let house = TestHouse::from_json(&fs::read_to_string(path)?)?;
        let got = diagnostics(&house.arrangement, &house.geometry);
        let fails = got.iter().filter(|d| d.verdict.as_str() == "fail").count();
        let agrees = got.len() == house.expected.len()
            && got.iter().zip(&house.expected).all(|(g, w)| agree(g, w));
        if agrees {
            agreeing += 1;
        }
        println!(
            "  {} {:<36} {:>2} diagnostics, {fails:>2} fail",
            if agrees { "ok  " } else { "DIFF" },
            house.name,
            got.len()
        );
    }
    println!("\n{agreeing} of {} houses agree.", files.len());
    Ok(())
}

/// The houses' agreement rule for one entry.
fn agree(got: &Diagnostic, want: &Expected) -> bool {
    got.test == want.test
        && got.verdict.as_str() == want.verdict
        && got.code == want.code
        && got.subjects == want.subjects
        && want.measured.is_none_or(|m| {
            got.measured
                .is_some_and(|g| (g - m).abs() <= want.tolerance.unwrap_or(0))
        })
}

/// A diagnostic as one line (wrapped), its subjects starting at column
/// `at`.
fn shown(d: &Diagnostic, at: usize) -> String {
    line(
        d.test.as_deref(),
        d.verdict.as_str(),
        &d.code,
        &d.subjects,
        d.measured,
        at,
    )
}

fn expected(e: &Expected, at: usize) -> String {
    line(
        e.test.as_deref(),
        &e.verdict,
        &e.code,
        &e.subjects,
        e.measured,
        at,
    )
}

fn line(
    test: Option<&str>,
    verdict: &str,
    code: &str,
    subjects: &[String],
    measured: Option<i64>,
    at: usize,
) -> String {
    let measured = measured.map(|m| format!("  = {m}")).unwrap_or_default();
    let subjects = wrap(&subjects.join(", "), 38, &" ".repeat(at));
    format!(
        "{:<3} {verdict:<4} {code:<24} {subjects}{measured}",
        test.unwrap_or("--")
    )
}

/// Wraps `text` at `width` columns, indenting the lines after the first.
fn wrap(text: &str, width: usize, indent: &str) -> String {
    let mut lines: Vec<String> = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last().map_or(0, String::len);
        if last > 0 && last + 1 + word.len() > width {
            lines.push(String::new());
        }
        if let Some(line) = lines.last_mut() {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines.join(&format!("\n{indent}"))
}
