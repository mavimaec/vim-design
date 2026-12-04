//! The arrangement's checks: pure functions over a house's geometry.
//!
//! A test answers `<function>.met` or `<function>.missed`; on a fail it
//! may answer `<function>.unresolved` (a subject names a room the house
//! does not have) or `<function>.unsupported` (the function has no check
//! yet). The structural check reads the arrangement alone and reports
//! codes such as `split.too_deep`. The conventions behind every measured
//! value are in `conformance/terra/README.md`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::geometry;
use crate::house::{Geometry, GeometryStair, GeometryStorey, Opening, Point};
use crate::record::{Arrangement, Part, Test};
use crate::vocabulary::{self, MAX_SPLIT_DEPTH, OPEN_BELOW, STAIR, WRAP};

/// The opening id a route starts from, and the test subject that names
/// it.
pub const ENTRANCE: &str = "entrance";

/// The test subject that stands for every room.
pub const ALL_ROOMS: &str = "all_rooms";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
}

impl Verdict {
    /// `"pass"` or `"fail"`, as a house writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Pass => "pass",
            Verdict::Fail => "fail",
        }
    }
}

/// One answer. `code` is a stable token, never a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// The test it answers; `None` for a structural finding or a stair
    /// side.
    pub test: Option<String>,
    pub verdict: Verdict,
    pub code: String,
    /// On a test: sorted. On a pass, the rooms measured; on a fail, the
    /// rooms that fell short. On a structural finding: the names it
    /// concerns, in the order the code defines.
    pub subjects: Vec<String>,
    /// The measured value (mm, or mm² for `area`), when the test
    /// measures one room.
    pub measured: Option<i64>,
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Display for Diagnostic {
    /// One line: `fail t3 area.missed [upper.bed_2] measured 15000000`.
    /// A structural finding or a stair side shows `-` for its test.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {} [{}]",
            self.verdict,
            self.test.as_deref().unwrap_or("-"),
            self.code,
            self.subjects.join(", ")
        )?;
        if let Some(measured) = self.measured {
            write!(f, " measured {measured}")?;
        }
        Ok(())
    }
}

/// Everything a house's `expected` pins, in its order: every test, then
/// the structural findings (each a fail with no test), then the stair
/// sides.
///
/// ```
/// use vim_design_arrangement::{TestHouse, diagnostics};
///
/// let text = include_str!(concat!(
///     env!("CARGO_MANIFEST_DIR"),
///     "/conformance/terra/houses/family-house.json"
/// ));
/// let house = TestHouse::from_json(text)?;
/// let found = diagnostics(&house.arrangement, &house.geometry);
///
/// // Each diagnostic lines up with the house's expected entry.
/// assert_eq!(found.len(), house.expected.len());
/// for (got, want) in found.iter().zip(&house.expected) {
///     assert_eq!(got.code, want.code);
///     assert_eq!(got.verdict.as_str(), want.verdict);
/// }
/// # Ok::<(), serde_json::Error>(())
/// ```
pub fn diagnostics(arrangement: &Arrangement, geometry: &Geometry) -> Vec<Diagnostic> {
    let mut found = run_tests(arrangement, geometry);
    found.extend(structure(arrangement));
    found.extend(stair_sides(arrangement, geometry));
    found
}

/// Every test of the arrangement, in its order.
pub fn run_tests(arrangement: &Arrangement, geometry: &Geometry) -> Vec<Diagnostic> {
    let model = Model::new(geometry, under_flight_rooms(arrangement));
    arrangement
        .tests
        .iter()
        .map(|t| answer(t, &model))
        .collect()
}

/// One test, with no room under a flight.
pub fn run_test(test: &Test, geometry: &Geometry) -> Diagnostic {
    answer(test, &Model::new(geometry, BTreeSet::new()))
}

fn answer(test: &Test, m: &Model) -> Diagnostic {
    let missing = unresolved(test, m);
    if !missing.is_empty() {
        return result(test, false, Some(".unresolved"), missing, None);
    }
    if test
        .op
        .as_deref()
        .is_some_and(|op| !vocabulary::OPS.contains(&op))
    {
        // an operator the checker does not know: it cannot answer
        return result(
            test,
            false,
            Some(".unsupported"),
            sorted(&test.subjects),
            None,
        );
    }
    match test.function.as_str() {
        "reachable" => reachable(test, m),
        "area" => measure(test, m, |_, r| geometry::area(r.outline)),
        "width" => measure(test, m, |_, r| geometry::box_sides(r.outline).0),
        "clear_height" => measure(test, m, |m, r| m.clear_height(r)),
        "fits" => fits(test, m),
        "windows_face" => windows_face(test, m),
        "walk" => walk(test, m),
        // passes by construction in 0.1: the real rule is not decided
        "supported" => result(test, true, None, sorted(&test.subjects), None),
        "protected_way_out" => protected_way_out(test, m),
        _ => result(
            test,
            false,
            Some(".unsupported"),
            sorted(&test.subjects),
            None,
        ),
    }
}

// ---- the checks --------------------------------------------------------

fn reachable(test: &Test, m: &Model) -> Diagnostic {
    let reached = m.reached_rooms();
    let missed: Vec<&str> = m
        .rooms()
        .filter(|r| !reached.contains(r.reference.as_str()) && r.kind != "stair_well")
        .map(|r| r.reference.as_str())
        .collect();
    if missed.is_empty() {
        let all: Vec<&str> = m.rooms().map(|r| r.reference.as_str()).collect();
        result(test, true, None, sorted(&all), None)
    } else {
        result(test, false, None, sorted(&missed), None)
    }
}

/// A measure of each subject room. A subject that is not a room (the
/// entrance, `all_rooms`) cannot be measured: the test answers
/// `<function>.unresolved` with those subjects, never a pass.
fn measure(test: &Test, m: &Model, measure: impl Fn(&Model, &RoomView) -> i64) -> Diagnostic {
    let not_rooms: Vec<&str> = test
        .subjects
        .iter()
        .map(String::as_str)
        .filter(|s| m.room(s).is_none())
        .collect();
    if !not_rooms.is_empty() {
        return result(test, false, Some(".unresolved"), sorted(&not_rooms), None);
    }
    let rooms: Vec<&RoomView> = test.subjects.iter().filter_map(|s| m.room(s)).collect();
    let failed: Vec<&str> = rooms
        .iter()
        .filter(|r| !compare(measure(m, r), test.op.as_deref(), test.limit))
        .map(|r| r.reference.as_str())
        .collect();
    let measured = match (test.subjects.len(), rooms.first()) {
        (1, Some(room)) => Some(measure(m, room)),
        _ => None,
    };
    verdict_over(test, &failed, measured)
}

fn fits(test: &Test, m: &Model) -> Diagnostic {
    let failed: Vec<&str> = test
        .subjects
        .iter()
        .filter(|s| {
            let (short, long) = m
                .room(s)
                .map(|r| geometry::box_sides(r.outline))
                .unwrap_or_default();
            test.item.as_ref().is_none_or(|item| {
                item.width_mm.min(item.length_mm) > short
                    || item.width_mm.max(item.length_mm) > long
            })
        })
        .map(String::as_str)
        .collect();
    verdict_over(test, &failed, None)
}

fn windows_face(test: &Test, m: &Model) -> Diagnostic {
    let failed: Vec<&str> = test
        .subjects
        .iter()
        .filter(|s| {
            !m.openings
                .iter()
                .any(|o| o.kind == "window" && o.between.contains(s) && o.faces == test.side)
        })
        .map(String::as_str)
        .collect();
    verdict_over(test, &failed, None)
}

fn walk(test: &Test, m: &Model) -> Diagnostic {
    let targets: Vec<&str> = test
        .subjects
        .iter()
        .map(String::as_str)
        .filter(|s| *s != ENTRANCE)
        .collect();
    let [target] = targets.as_slice() else {
        // a walk names one room besides the entrance
        return result(test, false, None, sorted(&targets), None);
    };
    match m.route(target) {
        None => result(test, false, None, vec![(*target).to_owned()], None),
        Some(route) => {
            // rounds half away from zero, as the C# checker does
            let length = route.length.round() as i64;
            let met = compare(length, test.op.as_deref(), test.limit);
            result(test, met, None, vec![(*target).to_owned()], Some(length))
        }
    }
}

fn protected_way_out(test: &Test, m: &Model) -> Diagnostic {
    let failed: Vec<&str> = test
        .subjects
        .iter()
        .map(String::as_str)
        .filter(|subject| {
            let (Some(room), Some(route)) = (m.room(subject), m.route(subject)) else {
                return true;
            };
            let voids = m
                .storey(room.storey)
                .map(|s| s.voids.as_slice())
                .unwrap_or_default();
            // the rooms of the subject's storey the way out walks
            // through, the subject included
            let mut walked: Vec<&str> = route.rooms;
            walked.push(*subject);
            let mut seen = BTreeSet::new();
            walked
                .into_iter()
                .filter(|r| seen.insert(*r))
                .filter_map(|r| m.room(r))
                .filter(|r| r.storey == room.storey)
                .any(|r| {
                    voids.iter().any(|v| {
                        v.protected != Some(true) && geometry::abuts(r.outline, &v.outline)
                    })
                })
        })
        .collect();
    verdict_over(test, &failed, None)
}

/// For every stair that states a side from the vocabulary:
/// `stair_side.met` when the stair's room (the room of its foot opening
/// whose kind is `stair`) reaches the edge of its storey's bounding box
/// on that side, `stair_side.missed` when it does not, and
/// `stair_side.unresolved` when the geometry has no such stair or room.
/// A side outside the vocabulary is reported once, by [`structure`].
pub fn stair_sides(arrangement: &Arrangement, geometry: &Geometry) -> Vec<Diagnostic> {
    let model = Model::new(geometry, BTreeSet::new());
    arrangement
        .stairs
        .iter()
        .filter_map(|stair| {
            let side = stair.side.as_deref().filter(|s| vocabulary::is_side(s))?;
            let (verdict, code) = match model.stair_stands_along(&stair.name, side) {
                Some(true) => (Verdict::Pass, "stair_side.met"),
                Some(false) => (Verdict::Fail, "stair_side.missed"),
                None => (Verdict::Fail, "stair_side.unresolved"),
            };
            Some(Diagnostic {
                test: None,
                verdict,
                code: code.to_owned(),
                subjects: vec![stair.name.clone()],
                measured: None,
            })
        })
        .collect()
}

// ---- structure -----------------------------------------------------------

/// The structural findings, on the arrangement alone: names resolve, at
/// most three levels of split, one wrap per storey, a stair in both
/// trees, `open_below` names a room on another storey, relations and
/// tests name things that exist. Each is a fail with no test.
pub fn structure(a: &Arrangement) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    let mut add = |code: &str, subjects: &[&str]| {
        found.push(Diagnostic {
            test: None,
            verdict: Verdict::Fail,
            code: code.to_owned(),
            subjects: subjects.iter().map(|s| (*s).to_owned()).collect(),
            measured: None,
        });
    };

    let rooms: BTreeSet<String> = a
        .storeys
        .iter()
        .flat_map(|s| {
            s.plan
                .room_names()
                .into_iter()
                .map(move |n| format!("{}.{n}", s.name))
        })
        .collect();
    let is_stair = |name: &str| a.stairs.iter().any(|s| s.name == name);

    for storey in &a.storeys {
        if depth(&storey.plan) > MAX_SPLIT_DEPTH {
            add("split.too_deep", &[&storey.name]);
        }
        if storey.plan.walk().iter().filter(|p| p.kind == WRAP).count() > 1 {
            add("wrap.more_than_one", &[&storey.name]);
        }

        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for name in storey.plan.room_names() {
            *counts.entry(name).or_default() += 1;
        }
        for (name, _) in counts.iter().filter(|(_, n)| **n > 1) {
            add("name.duplicate", &[&format!("{}.{name}", storey.name)]);
        }

        let own_prefix = format!("{}.", storey.name);
        for part in storey.plan.walk() {
            let reference = part.reference.as_deref().unwrap_or_default();
            if part.kind == STAIR && !is_stair(reference) {
                add("stair.unresolved", &[&storey.name, reference]);
            }
            if part.kind == OPEN_BELOW
                && !(part.reference.is_some()
                    && rooms.contains(reference)
                    && !reference.starts_with(&own_prefix))
            {
                add("open_below.unresolved", &[&storey.name, reference]);
            }
            if let Some(room) = &part.room
                && let Some(flight) = room.under_flight.as_deref()
                && !is_stair(flight)
            {
                add(
                    "stair.unresolved",
                    &[&format!("{}.{}", storey.name, room.name), flight],
                );
            }
        }
    }

    for stair in &a.stairs {
        if let Some(side) = stair.side.as_deref()
            && !vocabulary::is_side(side)
        {
            add("stair.side_unresolved", &[&stair.name, side]);
        }
        for end in [&stair.foot, &stair.head] {
            if !rooms.contains(end) {
                add("stair.end_unresolved", &[&stair.name, end]);
                continue;
            }
            let storey_name = end.split_once('.').map(|(s, _)| s).unwrap_or_default();
            let in_tree = a
                .storeys
                .iter()
                .find(|s| s.name == storey_name)
                .is_some_and(|s| {
                    s.plan.walk().iter().any(|p| {
                        p.kind == STAIR && p.reference.as_deref() == Some(stair.name.as_str())
                    })
                });
            if !in_tree {
                add("stair.missing_in_tree", &[&stair.name, storey_name]);
            }
        }
    }

    for relation in &a.relations {
        for subject in relation.subjects.iter().filter(|s| !resolves(a, &rooms, s)) {
            add("relation.unresolved", &[&relation.kind, subject]);
        }
    }

    for test in &a.tests {
        for subject in test.subjects.iter().filter(|s| {
            !(*s == ENTRANCE || *s == ALL_ROOMS)
                && !resolves(a, &rooms, s)
                && !a.storeys.iter().any(|st| st.name == **s)
        }) {
            add("test.unresolved", &[&test.id, subject]);
        }
    }

    found
}

fn resolves(a: &Arrangement, rooms: &BTreeSet<String>, subject: &str) -> bool {
    rooms.contains(subject)
        || a.stairs.iter().any(|s| s.name == subject)
        || subject == "site.street"
        || subject == "site.septic"
        || subject
            .strip_prefix("site.")
            .is_some_and(vocabulary::is_side)
}

fn depth(p: &Part) -> usize {
    if p.kind == vocabulary::SPLIT {
        1 + p.parts.iter().map(depth).max().unwrap_or(0)
    } else {
        0
    }
}

// ---- helpers ---------------------------------------------------------------

fn under_flight_rooms(a: &Arrangement) -> BTreeSet<String> {
    a.storeys
        .iter()
        .flat_map(|s| {
            s.plan
                .walk()
                .into_iter()
                .filter_map(|p| p.room.as_ref())
                .filter(|r| r.under_flight.is_some())
                .map(move |r| format!("{}.{}", s.name, r.name))
        })
        .collect()
}

/// The test's subjects that name no room (the entrance, `all_rooms` and,
/// for `supported`, a storey's name are not rooms but resolve), sorted.
fn unresolved(test: &Test, m: &Model) -> Vec<String> {
    let bad: Vec<&str> = test
        .subjects
        .iter()
        .map(String::as_str)
        .filter(|s| {
            !(*s == ENTRANCE || *s == ALL_ROOMS)
                && m.room(s).is_none()
                && !(test.function == "supported" && m.storey(s).is_some())
        })
        .collect();
    sorted(&bad)
}

/// True when `value op limit` holds, or there is no limit. An absent
/// operator reads as `>=`; an unknown one never gets here (`answer`).
fn compare(value: i64, op: Option<&str>, limit: Option<i64>) -> bool {
    let Some(limit) = limit else {
        return true;
    };
    match op {
        Some("<=") => value <= limit,
        Some("<") => value < limit,
        Some(">") => value > limit,
        Some("==") => value == limit,
        _ => value >= limit,
    }
}

/// Byte-order sort, as the C# checker's ordinal sort on these names.
fn sorted<S: AsRef<str>>(names: &[S]) -> Vec<String> {
    let mut out: Vec<String> = names.iter().map(|s| s.as_ref().to_owned()).collect();
    out.sort();
    out
}

/// A pass over all the test's subjects, or a fail over the ones that
/// fell short.
fn verdict_over(test: &Test, failed: &[&str], measured: Option<i64>) -> Diagnostic {
    if failed.is_empty() {
        result(test, true, None, sorted(&test.subjects), measured)
    } else {
        result(test, false, None, sorted(failed), measured)
    }
}

fn result(
    test: &Test,
    met: bool,
    suffix: Option<&str>,
    subjects: Vec<String>,
    measured: Option<i64>,
) -> Diagnostic {
    let suffix = suffix.unwrap_or(if met { ".met" } else { ".missed" });
    Diagnostic {
        test: Some(test.id.clone()),
        verdict: if met { Verdict::Pass } else { Verdict::Fail },
        code: format!("{}{suffix}", test.function),
        subjects,
        measured,
    }
}

// ---- the geometry as the checks read it --------------------------------------

struct RoomView<'a> {
    /// `"storey.name"`.
    reference: String,
    storey: &'a str,
    kind: &'a str,
    outline: &'a [Point],
    ceiling_mm: Option<i64>,
}

struct Route<'a> {
    length: f64,
    /// The rooms the route walks through, in order (a stair flight is
    /// in none).
    rooms: Vec<&'a str>,
}

struct Model<'a> {
    geometry: &'a Geometry,
    views: Vec<RoomView<'a>>,
    /// A reference to its view; a later room of the same name wins.
    index: BTreeMap<String, usize>,
    openings: Vec<&'a Opening>,
    under_flight: BTreeSet<String>,
}

impl<'a> Model<'a> {
    fn new(geometry: &'a Geometry, under_flight: BTreeSet<String>) -> Self {
        let mut views = Vec::new();
        let mut index = BTreeMap::new();
        for storey in &geometry.storeys {
            for room in &storey.rooms {
                let reference = format!("{}.{}", storey.name, room.name);
                index.insert(reference.clone(), views.len());
                views.push(RoomView {
                    reference,
                    storey: &storey.name,
                    kind: &room.kind,
                    outline: &room.outline,
                    ceiling_mm: room.ceiling_mm,
                });
            }
        }
        let openings = geometry.storeys.iter().flat_map(|s| &s.openings).collect();
        Model {
            geometry,
            views,
            index,
            openings,
            under_flight,
        }
    }

    /// Every room in the geometry's order. Each goes through `index`, so
    /// a name used twice on a storey yields its later room twice, as the
    /// C# checker's dictionary does.
    fn rooms(&self) -> impl Iterator<Item = &RoomView<'a>> {
        self.views.iter().filter_map(|v| self.room(&v.reference))
    }

    fn room(&self, reference: &str) -> Option<&RoomView<'a>> {
        self.index.get(reference).and_then(|i| self.views.get(*i))
    }

    fn is_room(&self, reference: &str) -> bool {
        self.index.contains_key(reference)
    }

    fn storey(&self, name: &str) -> Option<&'a GeometryStorey> {
        self.geometry.storeys.iter().find(|s| s.name == name)
    }

    fn opening(&self, id: &str) -> Option<&'a Opening> {
        self.openings.iter().copied().find(|o| o.id == id)
    }

    /// True when the stair's room reaches the edge of its storey's
    /// bounding box on `side`; `None` when the stair or its room is not
    /// in the geometry.
    fn stair_stands_along(&self, stair: &str, side: &str) -> Option<bool> {
        let stair = self.geometry.stairs.iter().find(|s| s.name == stair)?;
        let foot = self.opening(&stair.foot_opening)?;
        let room = foot
            .between
            .iter()
            .filter_map(|b| self.room(b))
            .find(|r| r.kind == "stair")?;
        let all: Vec<Point> = self
            .rooms()
            .filter(|r| r.storey == room.storey)
            .flat_map(|r| r.outline.iter().copied())
            .collect();
        let (room_min, room_max) = geometry::bounds(room.outline);
        let (all_min, all_max) = geometry::bounds(&all);
        match side {
            "east" => Some(room_max.x == all_max.x),
            "west" => Some(room_min.x == all_min.x),
            "north" => Some(room_max.y == all_max.y),
            "south" => Some(room_min.y == all_min.y),
            _ => None,
        }
    }

    /// The room's own storey height, or, when a void of a higher storey
    /// is open over it, from its floor to the top of that storey. A room
    /// under a flight is as high as the flight's underside over it
    /// (`ceiling_mm`), when the house states one.
    fn clear_height(&self, room: &RoomView) -> i64 {
        if let Some(soffit) = room.ceiling_mm
            && self.under_flight.contains(&room.reference)
        {
            return soffit;
        }
        let Some(own) = self.storey(room.storey) else {
            return 0;
        };
        let centre = geometry::box_centre(room.outline);
        let below = format!("{}.", own.name);
        self.geometry
            .storeys
            .iter()
            .filter(|s| s.elevation_mm > own.elevation_mm)
            .filter(|s| {
                s.voids.iter().any(|v| {
                    v.open_below.starts_with(&below) && geometry::contains(&v.outline, centre)
                })
            })
            // the lowest; on a tie the first, in the geometry's order
            .fold(None, |low: Option<&GeometryStorey>, s| match low {
                Some(l) if l.elevation_mm <= s.elevation_mm => Some(l),
                _ => Some(s),
            })
            .map_or(own.height_mm, |open| {
                open.elevation_mm + open.height_mm - own.elevation_mm
            })
    }

    /// The rooms reachable from the entrance over doors, gaps and
    /// stairs (a window never joins two rooms).
    fn reached_rooms(&self) -> BTreeSet<&'a str> {
        let mut reached = BTreeSet::new();
        let Some(entrance) = self.opening(ENTRANCE) else {
            return reached;
        };
        let mut queue: VecDeque<&'a str> = entrance
            .between
            .iter()
            .map(String::as_str)
            .filter(|b| self.is_room(b))
            .collect();
        reached.extend(queue.iter().copied());
        while let Some(room) = queue.pop_front() {
            for next in self.neighbours(room) {
                if reached.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        reached
    }

    fn neighbours(&self, room: &str) -> Vec<&'a str> {
        let mut found = Vec::new();
        for o in self
            .openings
            .iter()
            .filter(|o| o.kind != "window" && o.between.iter().any(|b| b == room))
        {
            found.extend(
                o.between
                    .iter()
                    .map(String::as_str)
                    .filter(|b| *b != room && self.is_room(b)),
            );
            for stair in self
                .geometry
                .stairs
                .iter()
                .filter(|s| s.foot_opening == o.id || s.head_opening == o.id)
            {
                let far = if stair.foot_opening == o.id {
                    &stair.head_opening
                } else {
                    &stair.foot_opening
                };
                found.extend(
                    self.openings
                        .iter()
                        .filter(|x| x.id == *far)
                        .flat_map(|x| x.between.iter().map(String::as_str))
                        .filter(|b| self.is_room(b)),
                );
            }
        }
        found
    }

    /// The shortest route over opening points from the opening
    /// `entrance` to the nearest entry opening of the room. Windows are
    /// not entries; a stair is crossed at its `walk_mm`. Ties keep the
    /// first found, in the geometry's opening order.
    fn route(&self, target: &str) -> Option<Route<'a>> {
        let nodes: Vec<&'a Opening> = self
            .openings
            .iter()
            .copied()
            .filter(|o| o.kind != "window")
            .collect();
        let source = nodes.iter().position(|o| o.id == ENTRANCE)?;

        let mut state = vec![Node::default(); nodes.len()];
        state.get_mut(source)?.dist = 0.0;

        for _ in 0..nodes.len() {
            let mut next: Option<(usize, f64)> = None;
            for (i, s) in state.iter().enumerate() {
                if !s.done && s.dist.is_finite() && next.is_none_or(|(_, d)| s.dist < d) {
                    next = Some((i, s.dist));
                }
            }
            let Some((u, du)) = next else {
                break;
            };
            let from = *nodes.get(u)?;
            state.get_mut(u)?.done = true;

            for (v, (to, s)) in nodes.iter().zip(state.iter_mut()).enumerate() {
                if s.done || v == u {
                    continue;
                }
                let (cost, room) = match self.stair_between(from, to) {
                    Some(stair) => (stair.walk_mm as f64, None),
                    None => {
                        let Some(room) = self.shared_room(from, to) else {
                            continue;
                        };
                        let dx = (from.at.x - to.at.x) as f64;
                        let dy = (from.at.y - to.at.y) as f64;
                        ((dx * dx + dy * dy).sqrt(), Some(room))
                    }
                };
                if du + cost < s.dist {
                    s.dist = du + cost;
                    s.prev = Some(u);
                    s.via = room;
                }
            }
        }

        let mut best: Option<(usize, f64)> = None;
        for (i, (node, s)) in nodes.iter().zip(&state).enumerate() {
            if node.between.iter().any(|b| b == target)
                && s.dist.is_finite()
                && best.is_none_or(|(_, d)| s.dist < d)
            {
                best = Some((i, s.dist));
            }
        }
        let (best, length) = best?;

        let mut rooms = Vec::new();
        let mut at = Some(best);
        // a predecessor chain is a tree; the bound only guards bad input
        for _ in 0..nodes.len() {
            let Some(s) = at.and_then(|i| state.get(i)) else {
                break;
            };
            rooms.extend(s.via);
            at = s.prev;
        }
        rooms.reverse();
        Some(Route { length, rooms })
    }

    fn stair_between(&self, a: &Opening, b: &Opening) -> Option<&'a GeometryStair> {
        self.geometry.stairs.iter().find(|s| {
            (s.foot_opening == a.id && s.head_opening == b.id)
                || (s.head_opening == a.id && s.foot_opening == b.id)
        })
    }

    /// The first room, in byte order, that both openings join.
    fn shared_room(&self, a: &'a Opening, b: &Opening) -> Option<&'a str> {
        let mut rooms: Vec<&'a str> = a
            .between
            .iter()
            .map(String::as_str)
            .filter(|r| self.is_room(r))
            .collect();
        rooms.sort_unstable();
        rooms.into_iter().find(|r| b.between.iter().any(|x| x == r))
    }
}

#[derive(Clone, Copy)]
struct Node<'a> {
    dist: f64,
    prev: Option<usize>,
    via: Option<&'a str>,
    done: bool,
}

impl Default for Node<'_> {
    fn default() -> Self {
        Node {
            dist: f64::INFINITY,
            prev: None,
            via: None,
            done: false,
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    /// One storey with one 4000 x 3000 room, `ground.bed`.
    fn one_room() -> Geometry {
        serde_json::from_str(
            r#"{ "storeys": [ { "name": "ground", "elevation_mm": 0, "height_mm": 2700,
                 "rooms": [ { "name": "bed", "kind": "bedroom", "outline": [
                   { "x": 0, "y": 0 }, { "x": 4000, "y": 0 },
                   { "x": 4000, "y": 3000 }, { "x": 0, "y": 3000 } ] } ] } ] }"#,
        )
        .expect("a geometry")
    }

    fn test(function: &str, subjects: &[&str], op: &str, limit: i64) -> Test {
        Test {
            id: "t1".to_owned(),
            function: function.to_owned(),
            subjects: subjects.iter().map(|s| (*s).to_owned()).collect(),
            op: Some(op.to_owned()),
            limit: Some(limit),
            side: None,
            item: None,
        }
    }

    #[test]
    fn a_measured_test_on_a_room_measures_it() {
        let d = run_test(&test("area", &["ground.bed"], ">=", 9_000_000), &one_room());
        assert_eq!(d.verdict, Verdict::Pass);
        assert_eq!(d.code, "area.met");
        assert_eq!(d.measured, Some(12_000_000));
    }

    #[test]
    fn a_measured_test_on_something_that_is_not_a_room_is_unresolved_never_a_pass() {
        for function in ["area", "width", "clear_height"] {
            for subject in [ENTRANCE, ALL_ROOMS] {
                let d = run_test(
                    &test(function, &[subject, "ground.bed"], ">=", 0),
                    &one_room(),
                );
                assert_eq!(d.verdict, Verdict::Fail, "{function}({subject})");
                assert_eq!(d.code, format!("{function}.unresolved"));
                assert_eq!(d.subjects, vec![subject.to_owned()]);
                assert_eq!(d.measured, None);
            }
        }
    }

    #[test]
    fn an_unknown_operator_is_refused() {
        let d = run_test(&test("width", &["ground.bed"], "=>", 900), &one_room());
        assert_eq!(d.verdict, Verdict::Fail);
        assert_eq!(d.code, "width.unsupported");
        assert_eq!(d.subjects, vec!["ground.bed".to_owned()]);
    }
}
