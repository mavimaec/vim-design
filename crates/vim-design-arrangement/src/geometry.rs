//! Integer plane geometry over a house's outlines (mm, mm²).
//!
//! No floating point decides a verdict here; only a walk's route length
//! is a float, and it is rounded to a whole mm. An empty outline has no
//! extent: its box is zero-sized at the origin.

use crate::house::Point;

/// The outline's area (shoelace), in mm².
pub fn area(outline: &[Point]) -> i64 {
    let twice: i64 = edges(outline)
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    twice.abs() / 2
}

/// The two sides of the outline's bounding box, shorter first.
pub fn box_sides(outline: &[Point]) -> (i64, i64) {
    let (min, max) = bounds(outline);
    let w = max.x - min.x;
    let h = max.y - min.y;
    if w <= h { (w, h) } else { (h, w) }
}

/// The centre of the bounding box (integer division, towards zero).
pub fn box_centre(outline: &[Point]) -> Point {
    let (min, max) = bounds(outline);
    Point {
        x: (min.x + max.x) / 2,
        y: (min.y + max.y) / 2,
    }
}

/// The corners of the bounding box, least first.
pub fn bounds(outline: &[Point]) -> (Point, Point) {
    let min_x = outline.iter().map(|p| p.x).min().unwrap_or(0);
    let min_y = outline.iter().map(|p| p.y).min().unwrap_or(0);
    let max_x = outline.iter().map(|p| p.x).max().unwrap_or(0);
    let max_y = outline.iter().map(|p| p.y).max().unwrap_or(0);
    (Point { x: min_x, y: min_y }, Point { x: max_x, y: max_y })
}

/// Point in polygon; a point on the boundary counts as inside.
pub fn contains(outline: &[Point], at: Point) -> bool {
    let mut inside = false;
    for (b, a) in edges(outline) {
        if on_segment(a, b, at) {
            return true;
        }
        if (a.y > at.y) != (b.y > at.y) {
            // x of the crossing against at.x, compared without division
            let lhs = (at.x - a.x) * (b.y - a.y);
            let rhs = (b.x - a.x) * (at.y - a.y);
            let crosses = if b.y - a.y > 0 { lhs < rhs } else { lhs > rhs };
            if crosses {
                inside = !inside;
            }
        }
    }
    inside
}

/// True when two outlines share a stretch of edge longer than zero. A
/// touch at a corner, or a collinear edge with no overlap, is not one.
pub fn abuts(first: &[Point], second: &[Point]) -> bool {
    edges(first).any(|(a1, a2)| edges(second).any(|(b1, b2)| shared_length(a1, a2, b1, b2) > 0))
}

/// Each edge of a closed outline, the last one back to the first point.
fn edges(outline: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .map(|(a, b)| (*a, *b))
}

fn on_segment(a: Point, b: Point, p: Point) -> bool {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) == 0
        && p.x >= a.x.min(b.x)
        && p.x <= a.x.max(b.x)
        && p.y >= a.y.min(b.y)
        && p.y <= a.y.max(b.y)
}

fn shared_length(a1: Point, a2: Point, b1: Point, b2: Point) -> i64 {
    let cross = |p: Point| (a2.x - a1.x) * (p.y - a1.y) - (a2.y - a1.y) * (p.x - a1.x);
    if cross(b1) != 0 || cross(b2) != 0 {
        return 0;
    }
    // collinear: the overlap of the two spans along the longer axis
    let along_x = (a2.x - a1.x).abs() >= (a2.y - a1.y).abs();
    let pos = |p: Point| if along_x { p.x } else { p.y };
    let lo = pos(a1).min(pos(a2)).max(pos(b1).min(pos(b2)));
    let hi = pos(a1).max(pos(a2)).min(pos(b1).max(pos(b2)));
    (hi - lo).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<Point> {
        vec![
            Point { x: x0, y: y0 },
            Point { x: x1, y: y0 },
            Point { x: x1, y: y1 },
            Point { x: x0, y: y1 },
        ]
    }

    #[test]
    fn area_and_box_of_a_rectangle() {
        let r = rect(0, 0, 4000, 3000);
        assert_eq!(area(&r), 12_000_000);
        assert_eq!(box_sides(&r), (3000, 4000));
        assert_eq!(box_centre(&r), Point { x: 2000, y: 1500 });
    }

    #[test]
    fn a_boundary_point_is_inside() {
        let r = rect(0, 0, 4000, 3000);
        assert!(contains(&r, Point { x: 0, y: 1000 }));
        assert!(contains(&r, Point { x: 2000, y: 1500 }));
        assert!(!contains(&r, Point { x: 5000, y: 1500 }));
    }

    #[test]
    fn a_shared_stretch_abuts_and_a_corner_does_not() {
        let a = rect(0, 0, 4000, 3000);
        assert!(abuts(&a, &rect(4000, 1000, 6000, 2000)));
        assert!(!abuts(&a, &rect(4000, 3000, 6000, 5000)));
        assert!(!abuts(&a, &rect(5000, 0, 6000, 3000)));
    }

    #[test]
    fn an_empty_outline_has_no_extent() {
        assert_eq!(area(&[]), 0);
        assert_eq!(box_sides(&[]), (0, 0));
        assert!(!contains(&[], Point { x: 0, y: 0 }));
    }
}
