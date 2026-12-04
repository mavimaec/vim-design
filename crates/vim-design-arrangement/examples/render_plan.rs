//! Draws a house's geometry as an SVG floor plan, one storey per panel,
//! with every failing test marked on the rooms it names.
//!
//! ```sh
//! cargo run -p vim-design-arrangement --example render_plan -- builtin plan.svg
//! cargo run -p vim-design-arrangement --example render_plan -- missed-tests-house plan.svg
//! cargo run -p vim-design-arrangement --example render_plan -- path/to/house.json plan.svg
//! ```
//!
//! `builtin` is the two-storey house of the `house_report` example; any
//! other name is a conformance house, or a path to a house file. The
//! SVG is written by hand (no dependency) and follows the reader's light
//! or dark mode.
//!
//! Every drawn element carries a `data-ref` naming what it draws, so a
//! page can link the plan to the source that built it: `ground.hall` (a
//! room, plus `stair:<name>` for a stair's room), `opening:<id>`,
//! `void:<storey>.<index>`, and `test:<id>` on a failing test's marks
//! (`check:<code>` for a finding no test asked for).

use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use vim_design_arrangement::builder::M2;
use vim_design_arrangement::geometry;
use vim_design_arrangement::house::{Geometry, GeometryStorey, Opening, Point, Room};
use vim_design_arrangement::record::{Arrangement, Test};
use vim_design_arrangement::{Diagnostic, TestHouse, Verdict, diagnostics};

// The house of the `house_report` example.
#[path = "house_report.rs"]
#[allow(dead_code)]
mod house_report;

/// The drawing's width in SVG units; it reads at about 600 px.
const WIDTH: f64 = 640.0;
const MARGIN: f64 = 24.0;
/// Room around a plan for the windows, the entrance and the north mark.
const PAD: f64 = 34.0;
/// The tallest a plan may be drawn.
const MAX_PLAN_HEIGHT: f64 = 440.0;

const STYLE: &str = "
.bg{fill:#fbfaf7}.ink{fill:#1d1d1b}.dim{fill:#6b6a66}
.room{fill:#ffffff;stroke:#1d1d1b;stroke-width:2}
.fail{fill:#fde8e6;stroke:#b3261e;stroke-width:2.5}
.stair{fill:#f1efe9;stroke:#1d1d1b;stroke-width:2}
.tread{stroke:#8a877f;stroke-width:1}
.void{fill:url(#hatch);stroke:#6b6a66;stroke-width:1.5;stroke-dasharray:6 4}
.hatch{stroke:#c9c6bd;stroke-width:1}
.cut{stroke:#fbfaf7;stroke-width:5}
.jamb{stroke:#1d1d1b;stroke-width:2}
.gap{stroke:#6b6a66;stroke-width:1;stroke-dasharray:3 3}
.win{stroke:#2a6fb0;stroke-width:4}
.arrow{stroke:#1d1d1b;stroke-width:2;fill:none}
.badge{fill:#b3261e}.badge-text{fill:#ffffff}
.under{fill-opacity:.72}
.hit{stroke:transparent;stroke-width:12}
.halo-room,.halo-fail,.halo-stair,.halo-void{paint-order:stroke;stroke-width:3.5px;stroke-linejoin:round}
.halo-room{stroke:#ffffff}.halo-fail{stroke:#fde8e6}.halo-stair{stroke:#f1efe9}.halo-void{stroke:#fbfaf7}
@media (prefers-color-scheme: dark){
.bg{fill:#1c1c1a}.ink{fill:#ecebe6}.dim{fill:#a3a19a}
.room{fill:#262624;stroke:#ecebe6}
.fail{fill:#4a2321;stroke:#f2867d}
.stair{fill:#2f2f2c;stroke:#ecebe6}
.tread{stroke:#7a776f}
.void{stroke:#a3a19a}.hatch{stroke:#4a4944}
.cut{stroke:#1c1c1a}.jamb{stroke:#ecebe6}.gap{stroke:#a3a19a}
.win{stroke:#6fa8dc}.arrow{stroke:#ecebe6}
.badge{fill:#f2867d}.badge-text{fill:#1c1c1a}
.halo-room{stroke:#262624}.halo-fail{stroke:#4a2321}.halo-stair{stroke:#2f2f2c}.halo-void{stroke:#1c1c1a}
}
text{font-family:system-ui,-apple-system,'Segoe UI',sans-serif}
";

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let wanted = args.next().unwrap_or_else(|| "builtin".to_owned());
    let out = PathBuf::from(args.next().unwrap_or_else(|| "plan.svg".to_owned()));

    let svg = if wanted == "builtin" {
        builtin()
    } else {
        let path = if wanted.ends_with(".json") {
            PathBuf::from(&wanted)
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("conformance/terra/houses")
                .join(format!("{wanted}.json"))
        };
        let house = TestHouse::from_json(&fs::read_to_string(&path)?)?;
        render(&house.name, &house.arrangement, &house.geometry)
    };

    fs::write(&out, svg)?;
    println!("wrote {}", out.display());
    Ok(())
}

/// The plan of `builtin`, the house of the `house_report` example: the
/// SVG committed as `docs/two-storey-house.svg`.
pub fn builtin() -> String {
    let (arrangement, geometry) = house_report::house();
    render(
        "A two-storey house, written in Rust",
        &arrangement,
        &geometry,
    )
}

/// A failing answer, numbered for the legend.
struct Failure<'a> {
    number: usize,
    diagnostic: &'a Diagnostic,
    test: Option<&'a Test>,
}

fn render(title: &str, arrangement: &Arrangement, geometry: &Geometry) -> String {
    let found = diagnostics(arrangement, geometry);
    let failures: Vec<Failure> = found
        .iter()
        .filter(|d| d.verdict == Verdict::Fail)
        .enumerate()
        .map(|(i, d)| Failure {
            number: i + 1,
            diagnostic: d,
            test: d
                .test
                .as_deref()
                .and_then(|id| arrangement.tests.iter().find(|t| t.id == id)),
        })
        .collect();

    // One scale for every storey, so the storeys line up.
    let points: Vec<Point> = geometry
        .storeys
        .iter()
        .flat_map(|s| {
            s.rooms
                .iter()
                .flat_map(|r| r.outline.iter())
                .chain(s.voids.iter().flat_map(|v| v.outline.iter()))
                .copied()
        })
        .collect();
    let (low, high) = geometry::bounds(&points);
    let span_x = (high.x - low.x).max(1) as f64;
    let span_y = (high.y - low.y).max(1) as f64;
    let scale = ((WIDTH - 2.0 * (MARGIN + PAD)) / span_x).min(MAX_PLAN_HEIGHT / span_y);

    let stairs: Vec<&str> = geometry.stairs.iter().map(|s| s.name.as_str()).collect();
    let mut body = String::new();
    let mut y = MARGIN;
    text(&mut body, MARGIN, y + 16.0, 18.0, "ink", 650, title);
    let failed = failures.len();
    let summary = format!(
        "{} of {} answers pass · {failed} fail",
        found.len() - failed,
        found.len()
    );
    text(&mut body, MARGIN, y + 36.0, 12.5, "dim", 400, &summary);
    y += 52.0;

    for storey in &geometry.storeys {
        let heading = format!(
            "{} · floor {:+.2} m · clear height {:.2} m",
            storey.name,
            storey.elevation_mm as f64 / 1000.0,
            storey.height_mm as f64 / 1000.0
        );
        text(&mut body, MARGIN, y + 16.0, 14.0, "ink", 600, &heading);
        y += 24.0;
        let frame = Frame {
            left: MARGIN + PAD + (WIDTH - 2.0 * (MARGIN + PAD) - span_x * scale) / 2.0,
            top: y + PAD,
            low,
            high,
            scale,
        };
        storey_plan(&mut body, &frame, storey, &stairs, &failures);
        y += span_y * scale + 2.0 * PAD + 18.0;
    }

    y = legend(&mut body, y, &failures);

    let height = y + MARGIN;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH} {height:.0}\" \
         width=\"{WIDTH}\" height=\"{height:.0}\" role=\"img\" aria-label=\"{}\">\n\
         <style>{STYLE}</style>\n\
         <defs><pattern id=\"hatch\" width=\"8\" height=\"8\" patternUnits=\"userSpaceOnUse\" \
         patternTransform=\"rotate(45)\"><line class=\"hatch\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"8\"/>\
         </pattern></defs>\n\
         <rect class=\"bg\" width=\"100%\" height=\"100%\"/>\n{body}</svg>\n",
        escape(title)
    )
}

/// Maps house millimetres (y north) to SVG units (y down).
struct Frame {
    left: f64,
    top: f64,
    low: Point,
    high: Point,
    scale: f64,
}

impl Frame {
    fn x(&self, x: i64) -> f64 {
        self.left + (x - self.low.x) as f64 * self.scale
    }
    fn y(&self, y: i64) -> f64 {
        self.top + (self.high.y - y) as f64 * self.scale
    }
    fn points(&self, outline: &[Point]) -> String {
        outline
            .iter()
            .map(|p| format!("{:.1},{:.1}", self.x(p.x), self.y(p.y)))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn storey_plan(
    out: &mut String,
    f: &Frame,
    storey: &GeometryStorey,
    stairs: &[&str],
    failures: &[Failure],
) {
    // north mark, top right
    let nx = f.x(f.high.x) + PAD - 12.0;
    let ny = f.y(f.high.y) - PAD + 6.0;
    let _ = writeln!(
        out,
        "<path class=\"arrow\" d=\"M{nx:.1},{:.1} L{nx:.1},{ny:.1} M{:.1},{:.1} L{nx:.1},{ny:.1} L{:.1},{:.1}\"/>",
        ny + 16.0,
        nx - 4.0,
        ny + 6.0,
        nx + 4.0,
        ny + 6.0
    );
    text(out, nx - 4.0, ny + 28.0, 10.0, "dim", 600, "N");

    for (i, void) in storey.voids.iter().enumerate() {
        let reference = escape(&format!("void:{}.{i}", storey.name));
        let _ = writeln!(
            out,
            "<polygon class=\"void\" data-ref=\"{reference}\" points=\"{}\"/>",
            f.points(&void.outline)
        );
        let (cx, cy) = centre(f, &void.outline);
        let what = if void.protected == Some(true) {
            "open to below, balustrade"
        } else {
            "open to below"
        };
        label(
            out,
            &reference,
            (cx, cy),
            box_px(f, &void.outline),
            &["(void)", what],
            "halo-void",
        );
    }

    // The rooms, a stair first so that a room under its flight lies on
    // top of it; then every label, so that no fill covers one.
    let marked: Vec<(&Room, Vec<usize>)> = storey
        .rooms
        .iter()
        .map(|room| {
            let reference = format!("{}.{}", storey.name, room.name);
            let marks = failures
                .iter()
                .filter(|fl| names(fl.diagnostic, &reference, room))
                .map(|fl| fl.number)
                .collect();
            (room, marks)
        })
        .collect();
    let stairs_first = marked
        .iter()
        .filter(|(r, _)| is_stair(r))
        .chain(marked.iter().filter(|(r, _)| !is_stair(r)));
    for (room, marks) in stairs_first {
        let mut class = fill(room, marks).to_owned();
        if room.ceiling_mm.is_some() {
            // under a flight: let the treads show through
            class.push_str(" under");
        }
        let reference = room_ref(storey, room, stairs);
        let _ = writeln!(
            out,
            "<polygon class=\"{class}\" data-ref=\"{reference}\" points=\"{}\"/>",
            f.points(&room.outline)
        );
        if is_stair(room) {
            treads(out, f, room, &reference);
        }
    }
    for (room, marks) in &marked {
        let (lo, hi) = free_box(storey, room);
        let (cx, cy) = (f.x((lo.x + hi.x) / 2), f.y((lo.y + hi.y) / 2));
        let size = (
            (hi.x - lo.x) as f64 * f.scale,
            (hi.y - lo.y) as f64 * f.scale,
        );
        let second = match room.kind.as_str() {
            "stair" => "flight".to_owned(),
            "stair_well" => "stair well".to_owned(),
            _ => format!("{:.1} m²", geometry::area(&room.outline) as f64 / M2 as f64),
        };
        let halo = format!("halo-{}", fill(room, marks));
        label(
            out,
            &room_ref(storey, room, stairs),
            (cx, cy),
            size,
            &[room.name.as_str(), second.as_str()],
            &halo,
        );
        badges(out, f, room, marks, failures);
    }

    for opening in &storey.openings {
        draw_opening(out, f, storey, opening);
    }
}

/// A room's `data-ref`: its reference, and its stair's for a stair's room.
fn room_ref(storey: &GeometryStorey, room: &Room, stairs: &[&str]) -> String {
    let mut reference = format!("{}.{}", storey.name, room.name);
    if is_stair(room) && stairs.contains(&room.name.as_str()) {
        let _ = write!(reference, " stair:{}", room.name);
    }
    escape(&reference)
}

/// A failing answer's `data-ref`: its test, or its code when no test
/// asked for it.
fn failure_ref(fl: &Failure) -> String {
    let d = fl.diagnostic;
    escape(
        &d.test
            .as_deref()
            .map_or_else(|| format!("check:{}", d.code), |id| format!("test:{id}")),
    )
}

fn is_stair(room: &Room) -> bool {
    room.kind == "stair" || room.kind == "stair_well"
}

/// The room's fill: failing, a stair, or a plain room.
fn fill(room: &Room, marks: &[usize]) -> &'static str {
    if !marks.is_empty() {
        "fail"
    } else if is_stair(room) {
        "stair"
    } else {
        "room"
    }
}

/// Where a room's label goes: its bounding box, less the part another
/// room of the storey covers across its whole height or width (a room
/// under a stair's flight).
fn free_box(storey: &GeometryStorey, room: &Room) -> (Point, Point) {
    let (mut lo, mut hi) = geometry::bounds(&room.outline);
    for other in storey.rooms.iter().filter(|o| !std::ptr::eq(*o, room)) {
        let (olo, ohi) = geometry::bounds(&other.outline);
        let inside = olo.x >= lo.x && ohi.x <= hi.x && olo.y >= lo.y && ohi.y <= hi.y;
        if !inside || (olo == lo && ohi == hi) {
            continue;
        }
        if olo.y == lo.y && ohi.y == hi.y {
            // keep the wider side
            if olo.x - lo.x >= hi.x - ohi.x {
                hi.x = olo.x;
            } else {
                lo.x = ohi.x;
            }
        } else if olo.x == lo.x && ohi.x == hi.x {
            if olo.y - lo.y >= hi.y - ohi.y {
                hi.y = olo.y;
            } else {
                lo.y = ohi.y;
            }
        }
    }
    (lo, hi)
}

/// True when a failing answer names this room: its reference, or a
/// stair's name for the stair's own room.
fn names(d: &Diagnostic, reference: &str, room: &Room) -> bool {
    d.subjects
        .iter()
        .any(|s| s == reference || (d.code.starts_with("stair_side") && *s == room.name))
}

/// A room's bounding box in SVG units: (width, height).
fn box_px(f: &Frame, outline: &[Point]) -> (f64, f64) {
    let (lo, hi) = geometry::bounds(outline);
    (
        (hi.x - lo.x) as f64 * f.scale,
        (hi.y - lo.y) as f64 * f.scale,
    )
}

fn centre(f: &Frame, outline: &[Point]) -> (f64, f64) {
    let c = geometry::box_centre(outline);
    (f.x(c.x), f.y(c.y))
}

/// A two-line label at a room's centre; turned upright when the room is
/// tall and too narrow for it, and set smaller when it fits neither way.
fn label(
    out: &mut String,
    reference: &str,
    (cx, cy): (f64, f64),
    (w, h): (f64, f64),
    lines: &[&str],
    halo: &str,
) {
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f64;
    let width_at = |size: f64| longest * size * 0.58;
    let mut size = 12.5;
    let upright = width_at(size) > w - 8.0 && h > w;
    let room_for = (if upright { h } else { w }) - 8.0;
    while width_at(size) > room_for && size > 8.5 {
        size -= 0.5;
    }
    let rotate = if upright {
        format!(" transform=\"rotate(-90 {cx:.1} {cy:.1})\"")
    } else {
        String::new()
    };
    let (first, rest) = lines.split_first().map_or(("", &[][..]), |(a, b)| (*a, b));
    let _ = write!(
        out,
        "<g data-ref=\"{reference}\"{rotate}><text x=\"{cx:.1}\" y=\"{:.1}\" font-size=\"{size}\" font-weight=\"{}\" \
         text-anchor=\"middle\" class=\"ink {halo}\">{}</text>",
        cy - 2.0,
        if halo == "halo-void" { 500 } else { 650 },
        escape(first)
    );
    for (i, line) in rest.iter().enumerate() {
        let _ = write!(
            out,
            "<text x=\"{cx:.1}\" y=\"{:.1}\" font-size=\"{:.1}\" text-anchor=\"middle\" class=\"dim {halo}\">{}</text>",
            cy + 2.0 + (i as f64 + 1.0) * (size - 0.5),
            size - 1.5,
            escape(line)
        );
    }
    let _ = writeln!(out, "</g>");
}

/// Treads across a stair's room, along its longer side.
fn treads(out: &mut String, f: &Frame, room: &Room, reference: &str) {
    let (lo, hi) = geometry::bounds(&room.outline);
    let along_x = hi.x - lo.x >= hi.y - lo.y;
    let steps = 10;
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let (x1, y1, x2, y2) = if along_x {
            let x = f.x(lo.x) + t * (hi.x - lo.x) as f64 * f.scale;
            (x, f.y(lo.y), x, f.y(hi.y))
        } else {
            let y = f.y(lo.y) - t * (hi.y - lo.y) as f64 * f.scale;
            (f.x(lo.x), y, f.x(hi.x), y)
        };
        let _ = writeln!(
            out,
            "<line class=\"tread\" data-ref=\"{reference}\" x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\"/>"
        );
    }
}

/// Numbered marks in a room's north-west corner, one per failing answer
/// that names it.
fn badges(out: &mut String, f: &Frame, room: &Room, marks: &[usize], failures: &[Failure]) {
    let (lo, hi) = geometry::bounds(&room.outline);
    let (x0, y0) = (f.x(lo.x) + 11.0, f.y(hi.y) + 11.0);
    for (i, number) in marks.iter().enumerate() {
        let x = x0 + i as f64 * 19.0;
        let reference = failures
            .iter()
            .find(|fl| fl.number == *number)
            .map(failure_ref)
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "<g data-ref=\"{reference}\"><circle class=\"badge\" cx=\"{x:.1}\" cy=\"{y0:.1}\" r=\"8\"/>\
             <text class=\"badge-text\" x=\"{x:.1}\" y=\"{:.1}\" font-size=\"10.5\" \
             font-weight=\"700\" text-anchor=\"middle\">{number}</text></g>",
            y0 + 3.7
        );
    }
}

/// A door (jambs), a gap (dashed) or a window (a blue bar) on the edge it
/// sits on; the entrance gets an arrow from outside.
fn draw_opening(out: &mut String, f: &Frame, storey: &GeometryStorey, o: &Opening) {
    let vertical = storey
        .rooms
        .iter()
        .flat_map(|r| edges(&r.outline))
        .find(|(a, b)| on_segment(o.at, *a, *b))
        .is_some_and(|(a, b)| a.x == b.x);
    let half = o.width_mm / 2;
    let (a, b) = if vertical {
        (
            Point::new(o.at.x, o.at.y - half),
            Point::new(o.at.x, o.at.y + half),
        )
    } else {
        (
            Point::new(o.at.x - half, o.at.y),
            Point::new(o.at.x + half, o.at.y),
        )
    };
    let (x1, y1, x2, y2) = (f.x(a.x), f.y(a.y), f.x(b.x), f.y(b.y));
    let segment = |class: &str| {
        format!(
            "<line class=\"{class}\" x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\"/>"
        )
    };
    let _ = writeln!(
        out,
        "<g data-ref=\"{}\">",
        escape(&format!("opening:{}", o.id))
    );
    if o.kind == "window" {
        let _ = writeln!(out, "{}", segment("win"));
        // a wide transparent stroke over the opening, so it is easy to point at
        let _ = writeln!(out, "{}</g>", segment("hit"));
        return;
    }
    let _ = writeln!(out, "{}", segment("cut"));
    if o.kind == "gap" {
        let _ = writeln!(out, "{}", segment("gap"));
    }
    // jambs, across the wall
    let (jx, jy) = if vertical { (4.0, 0.0) } else { (0.0, 4.0) };
    for (x, y) in [(x1, y1), (x2, y2)] {
        let _ = writeln!(
            out,
            "<line class=\"jamb\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>",
            x - jx,
            y - jy,
            x + jx,
            y + jy
        );
    }
    if o.id == "entrance" {
        entrance(out, f, o);
    }
    let _ = writeln!(out, "{}</g>", segment("hit"));
}

fn entrance(out: &mut String, f: &Frame, o: &Opening) {
    let (x, y) = (f.x(o.at.x), f.y(o.at.y));
    // from outside, toward the door
    let (dx, dy) = match o.faces.as_deref() {
        Some("north") => (0.0, -1.0),
        Some("east") => (1.0, 0.0),
        Some("west") => (-1.0, 0.0),
        _ => (0.0, 1.0),
    };
    let (sx, sy) = (x + dx * 26.0, y + dy * 26.0);
    let (ex, ey) = (x + dx * 6.0, y + dy * 6.0);
    let (px, py) = (-dy, dx);
    let _ = writeln!(
        out,
        "<path class=\"arrow\" d=\"M{sx:.1},{sy:.1} L{ex:.1},{ey:.1} M{:.1},{:.1} L{ex:.1},{ey:.1} L{:.1},{:.1}\"/>",
        ex + dx * 6.0 + px * 4.0,
        ey + dy * 6.0 + py * 4.0,
        ex + dx * 6.0 - px * 4.0,
        ey + dy * 6.0 - py * 4.0
    );
    let anchor = if dx > 0.0 {
        "start"
    } else if dx < 0.0 {
        "end"
    } else {
        "middle"
    };
    let (tx, ty) = (
        sx + dx * 4.0,
        sy + dy * 4.0 + if dy > 0.0 { 9.0 } else { 0.0 },
    );
    let _ = writeln!(
        out,
        "<text x=\"{tx:.1}\" y=\"{ty:.1}\" font-size=\"10.5\" text-anchor=\"{anchor}\" class=\"dim\">entrance</text>"
    );
}

fn edges(outline: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    outline
        .iter()
        .copied()
        .zip(outline.iter().copied().cycle().skip(1))
}

fn on_segment(p: Point, a: Point, b: Point) -> bool {
    let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    cross == 0
        && p.x >= a.x.min(b.x)
        && p.x <= a.x.max(b.x)
        && p.y >= a.y.min(b.y)
        && p.y <= a.y.max(b.y)
}

/// The failing answers, numbered as on the plan. Returns the new bottom.
fn legend(out: &mut String, mut y: f64, failures: &[Failure]) -> f64 {
    if failures.is_empty() {
        text(
            out,
            MARGIN,
            y + 14.0,
            12.5,
            "dim",
            400,
            "Every answer passes.",
        );
        return y + 20.0;
    }
    text(out, MARGIN, y + 14.0, 13.0, "ink", 650, "What fails");
    y += 26.0;
    for fl in failures {
        let _ = writeln!(out, "<g data-ref=\"{}\">", failure_ref(fl));
        let _ = writeln!(
            out,
            "<circle class=\"badge\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"8\"/>\
             <text class=\"badge-text\" x=\"{:.1}\" y=\"{:.1}\" font-size=\"10.5\" \
             font-weight=\"700\" text-anchor=\"middle\">{}</text>",
            MARGIN + 8.0,
            y + 5.0,
            MARGIN + 8.0,
            y + 8.7,
            fl.number
        );
        for (i, line) in wrap(&explain(fl), 78).iter().enumerate() {
            let weight = if i == 0 { 500 } else { 400 };
            text(out, MARGIN + 24.0, y + 9.0, 12.0, "ink", weight, line);
            y += 16.0;
        }
        let _ = writeln!(out, "</g>");
        y += 4.0;
    }
    y
}

/// `t3 area.missed: upper.bed_2 measures 15.00 m², asked >= 16.00 m²`.
fn explain(fl: &Failure) -> String {
    let d = fl.diagnostic;
    let who = d.subjects.join(", ");
    let Some(test) = fl.test else {
        return format!("{}: {who}", d.code);
    };
    let mut line = format!("{} {}: {who}", test.id, d.code);
    if let Some(m) = d.measured {
        let _ = write!(line, " measures {}", amount(&test.function, m));
    }
    match (&test.op, test.limit, &test.side, &test.item) {
        (Some(op), Some(limit), _, _) => {
            let _ = write!(line, ", asked {op} {}", amount(&test.function, limit));
        }
        (_, _, Some(side), _) => {
            let _ = write!(line, ", asked windows facing {side}");
        }
        (_, _, _, Some(item)) => {
            let _ = write!(
                line,
                ", asked to fit a {} {}x{} mm",
                item.name, item.width_mm, item.length_mm
            );
        }
        _ => {}
    }
    line
}

fn amount(function: &str, value: i64) -> String {
    if function == "area" {
        format!("{:.2} m²", value as f64 / M2 as f64)
    } else {
        format!("{:.2} m", value as f64 / 1000.0)
    }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::new()];
    for word in text.split_whitespace() {
        let last = lines.last().map_or(0, |l| l.chars().count());
        if last > 0 && last + 1 + word.chars().count() > width {
            lines.push(String::new());
        }
        if let Some(line) = lines.last_mut() {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    lines
}

fn text(out: &mut String, x: f64, y: f64, size: f64, class: &str, weight: u16, s: &str) {
    let _ = writeln!(
        out,
        "<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" font-weight=\"{weight}\" class=\"{class}\">{}</text>",
        escape(s)
    );
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
