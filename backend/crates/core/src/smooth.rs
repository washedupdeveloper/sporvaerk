//! Outline rules: the pocket builder's smoothing and the tracer's vertex placement.
//!
//! A trace becomes vertices a person drags (`editable_ring`). A pocket is smoothed:
//! "Smooth or simplify first, clearance last": Douglas-Peucker at a tolerance that depends
//! on the trace noise (not the tool's size), Chaikin support points that bound a corner's
//! influence to a fixed span, three Chaikin iterations, then a clean at 0.05 mm to collapse
//! the collinear runs Chaikin leaves behind.

use crate::Point;

/// The span of the Chaikin corner influence, mm: 2 mm keeps a smoothed right angle within
/// about 0.4 mm of the corner.
pub const CHAIKIN_CORNER_SPAN_MM: f64 = 2.0;
/// The second Douglas-Peucker tolerance applied after Chaikin, mm: dense Chaikin output
/// leaves near-collinear points that cause clipper chord artefacts.
pub const POST_CHAIKIN_TOLERANCE_MM: f64 = 0.05;
/// Refinement of the outline geometry after smoothing, mm.
pub const CLEAN_TOLERANCE_MM: f64 = 0.05;
/// The smoothing level a traced outline and a pocket use when none is given.
pub const DEFAULT_SMOOTH_LEVEL: f64 = 0.5;
/// How many Chaikin iterations the smoothing step runs.
pub const CHAIKIN_ITERATIONS: usize = 3;
/// A ring this short is never reduced: it is already a simple outline.
pub const MIN_SIMPLIFY_POINTS: usize = 8;

/// The Douglas-Peucker tolerance for a smoothing level in 0..1, absolute millimetres.
/// Trace noise is a property of the camera/mask resolution, not the tool, so the tolerance
/// does not scale with the outline's size.
pub fn smooth_epsilon(level: f64) -> f64 {
    let level = level.clamp(0.0, 1.0);
    0.3 + level * 1.2
}

fn perp_distance(p: Point, a: Point, b: Point) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-12 {
        return ((p.x - a.x).powi(2) + (p.y - a.y).powi(2)).sqrt();
    }
    ((dx * (a.y - p.y) - (a.x - p.x) * dy) / len).abs()
}

/// Douglas-Peucker on an open polyline: keep the points that deviate from the chord by more
/// than `tolerance` millimetres.
fn simplify_open(points: &[Point], tolerance: f64) -> Vec<Point> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0usize, points.len() - 1)];
    while let Some((i, j)) = stack.pop() {
        if j <= i + 1 {
            continue;
        }
        let a = points[i];
        let b = points[j];
        let mut best = -1.0;
        let mut idx = 0usize;
        for (k, &p) in points.iter().enumerate().take(j).skip(i + 1) {
            let d = perp_distance(p, a, b);
            if d > best {
                best = d;
                idx = k;
            }
        }
        if best > tolerance {
            keep[idx] = true;
            stack.push((i, idx));
            stack.push((idx, j));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

/// Douglas-Peucker on a closed ring, the way the legacy pipeline reduced its outlines.
///
/// The ring is closed by repeating its first point, simplified as one open polyline from
/// index 0, and the repeated end point dropped. A ring of 8 points or fewer is left alone —
/// the legacy shortcut that keeps a simple outline untouched — and a reduction that would
/// leave fewer than 3 points is discarded.
pub fn simplify_ring(ring: &[Point], tolerance: f64) -> Vec<Point> {
    if ring.len() <= MIN_SIMPLIFY_POINTS {
        return ring.to_vec();
    }
    let mut open = ring.to_vec();
    open.push(ring[0]);
    let mut out = simplify_open(&open, tolerance);
    out.pop();
    if out.len() >= 3 { out } else { ring.to_vec() }
}

/// Insert Chaikin support points so corner influence is bounded without sampling straight
/// interiors: on an edge longer than the corner span, points are placed `span` in from each
/// end (or at the midpoint when the edge is shorter than twice the span).
pub fn add_chaikin_support_points(points: &[Point], corner_span_mm: f64) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len() * 3);
    for i in 0..points.len() {
        let p0 = points[i];
        let p1 = points[(i + 1) % points.len()];
        out.push(p0);
        let length = ((p1.x - p0.x).powi(2) + (p1.y - p0.y).powi(2)).sqrt();
        if length <= corner_span_mm {
            continue;
        }
        if length <= 2.0 * corner_span_mm {
            out.push(Point {
                x: (p0.x + p1.x) / 2.0,
                y: (p0.y + p1.y) / 2.0,
            });
        } else {
            let t = corner_span_mm / length;
            out.push(Point {
                x: p0.x + (p1.x - p0.x) * t,
                y: p0.y + (p1.y - p0.y) * t,
            });
            out.push(Point {
                x: p0.x + (p1.x - p0.x) * (1.0 - t),
                y: p0.y + (p1.y - p0.y) * (1.0 - t),
            });
        }
    }
    out
}

/// Chaikin corner-cutting subdivision: each edge is replaced by two points at 1/4 and 3/4.
/// The result stays inside the control polygon.
pub fn chaikin_smooth(points: &[Point], iterations: usize) -> Vec<Point> {
    let mut result = points.to_vec();
    for _ in 0..iterations {
        let mut next = Vec::with_capacity(result.len() * 2);
        let n = result.len();
        for i in 0..n {
            let p0 = result[i];
            let p1 = result[(i + 1) % n];
            next.push(Point {
                x: 0.75 * p0.x + 0.25 * p1.x,
                y: 0.75 * p0.y + 0.25 * p1.y,
            });
            next.push(Point {
                x: 0.25 * p0.x + 0.75 * p1.x,
                y: 0.25 * p0.y + 0.75 * p1.y,
            });
        }
        result = next;
    }
    result
}

/// The smooth step: simplify at the level's tolerance, bound the corner influence, subdivide,
/// then clean at 0.05 mm. Rings shorter than 4 points are returned as given.
pub fn smooth_ring(ring: &[Point], level: f64) -> Vec<Point> {
    if ring.len() < 4 {
        return ring.to_vec();
    }
    let simplified = simplify_ring(ring, smooth_epsilon(level));
    let supported = add_chaikin_support_points(&simplified, CHAIKIN_CORNER_SPAN_MM);
    let smoothed = chaikin_smooth(&supported, CHAIKIN_ITERATIONS);
    simplify_ring(&smoothed, CLEAN_TOLERANCE_MM)
}

/// Two neighbouring vertices of a traced outline are never closer than this, mm.
pub const TRACE_MIN_SPACING_MM: f64 = 1.0;
/// No edge of a traced outline is longer than this, mm.
pub const TRACE_MAX_EDGE_MM: f64 = 15.0;

/// The Douglas-Peucker tolerance for a traced outline at a smoothing level in 0..1, mm.
pub fn trace_tolerance(level: f64) -> f64 {
    0.2 + level.clamp(0.0, 1.0) * 0.4
}

/// An open run of a traced outline as vertices a person can drag: simplified, thinned to the
/// minimum spacing, long edges split evenly. Both ends are kept.
pub fn editable_line(line: &[Point], level: f64) -> Vec<Point> {
    editable(line, level, 3)
}

/// `editable_line` that never thins below `floor` points. A run that simplifies to fewer
/// encloses no area and is returned unsplit.
fn editable(line: &[Point], level: f64, floor: usize) -> Vec<Point> {
    let dist = |a: Point, b: Point| (a.x - b.x).hypot(a.y - b.y);
    let mut kept = simplify_open(line, trace_tolerance(level));
    if kept.len() < floor {
        return kept;
    }
    while kept.len() > floor {
        let (i, gap) = (1..kept.len())
            .map(|i| (i, dist(kept[i - 1], kept[i])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("more than two points");
        if gap >= TRACE_MIN_SPACING_MM {
            break;
        }
        // of the closest pair, drop the vertex that changes the line less
        let cost = |k: usize| match kept.get(k + 1) {
            Some(&next) if k > 0 => perp_distance(kept[k], kept[k - 1], next),
            _ => f64::INFINITY,
        };
        kept.remove(if cost(i - 1) <= cost(i) { i - 1 } else { i });
    }
    kept.windows(2)
        .flat_map(|w| {
            let (a, b) = (w[0], w[1]);
            let steps = (dist(a, b) / TRACE_MAX_EDGE_MM).ceil().max(1.0) as usize;
            (0..steps).map(move |s| {
                let t = s as f64 / steps as f64;
                Point {
                    x: a.x + (b.x - a.x) * t,
                    y: a.y + (b.y - a.y) * t,
                }
            })
        })
        .chain(kept.last().copied())
        .collect()
}

/// `editable_line` on a closed ring.
pub fn editable_ring(ring: &[Point], level: f64) -> Vec<Point> {
    let mut line = ring.to_vec();
    line.extend(ring.first());
    // 4: a ring's first point is repeated as its last
    let mut out = editable(&line, level, 4);
    out.pop();
    out
}

/// The plain simplify step: Douglas-Peucker at the caller's tolerance.
pub fn simplify_outline(ring: &[Point], tolerance: f64) -> Vec<Point> {
    simplify_ring(ring, tolerance)
}

/// The prepared outline for a tool: smooth at `level`, or keep the ring's vertices exactly
/// (`smoothed = false`). The clearance is the caller's to grow afterwards.
pub fn prepare_outline(outline: &[Point], smoothed: bool, level: f64) -> Vec<Point> {
    if smoothed {
        smooth_ring(outline, level)
    } else {
        outline.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> Vec<Point> {
        vec![
            Point { x: -20.0, y: -10.0 },
            Point { x: 20.0, y: -10.0 },
            Point { x: 20.0, y: 10.0 },
            Point { x: -20.0, y: 10.0 },
        ]
    }

    #[test]
    fn the_smoothing_level_sets_the_douglas_peucker_tolerance() {
        assert!((smooth_epsilon(0.0) - 0.3).abs() < 1e-12);
        assert!((smooth_epsilon(0.5) - 0.9).abs() < 1e-12);
        assert!((smooth_epsilon(1.0) - 1.5).abs() < 1e-12);
        assert!((smooth_epsilon(5.0) - 1.5).abs() < 1e-12, "clamped");
        assert!((smooth_epsilon(-1.0) - 0.3).abs() < 1e-12, "clamped");
    }

    #[test]
    fn an_editable_ring_thins_close_vertices_and_splits_long_edges() {
        assert!((trace_tolerance(0.5) - 0.4).abs() < 1e-12);
        // a 40 x 10 rectangle with two vertices 0.78 mm apart at one corner
        let ring = [
            (0.0, 0.0),
            (40.0, 0.0),
            (40.0, 10.0),
            (39.5, 10.6),
            (0.0, 10.0),
        ]
        .map(|(x, y)| Point { x, y });
        let out = editable_ring(&ring, 0.5);
        for (a, b) in out.iter().zip(out.iter().cycle().skip(1)) {
            let edge = (a.x - b.x).hypot(a.y - b.y);
            assert!(
                (TRACE_MIN_SPACING_MM..=TRACE_MAX_EDGE_MM).contains(&edge),
                "edge {edge}"
            );
        }
    }

    #[test]
    fn a_ring_narrower_than_the_tolerance_is_not_split_into_a_folded_polygon() {
        let slot = [(0.0, 0.0), (40.0, 0.0), (40.0, 0.1), (0.0, 0.1)].map(|(x, y)| Point { x, y });
        assert!(editable_ring(&slot, 0.5).len() < 3);
    }

    #[test]
    fn an_editable_line_thins_down_to_three_vertices() {
        // two of its four vertices are 0.85 mm apart
        let half = [(0.0, 0.0), (6.0, 0.0), (6.6, 0.6), (0.0, 8.0)].map(|(x, y)| Point { x, y });
        assert_eq!(editable_line(&half, 0.5), [half[0], half[2], half[3]]);
    }

    #[test]
    fn a_simple_rectangle_is_left_alone_by_simplify() {
        let out = simplify_ring(&rect(), 0.9);
        assert_eq!(out.len(), 4);
    }

    #[test]
    fn support_points_bound_the_corner_influence() {
        let sup = add_chaikin_support_points(&rect(), CHAIKIN_CORNER_SPAN_MM);
        assert_eq!(sup.len(), 12, "4 corners + 2 per edge");
        let small = add_chaikin_support_points(
            &[
                Point { x: 0.0, y: 0.0 },
                Point { x: 3.0, y: 0.0 },
                Point { x: 3.0, y: 3.0 },
                Point { x: 0.0, y: 3.0 },
            ],
            CHAIKIN_CORNER_SPAN_MM,
        );
        assert_eq!(small.len(), 8, "4 corners + one midpoint per edge");
        let tiny = add_chaikin_support_points(
            &[
                Point { x: 0.0, y: 0.0 },
                Point { x: 1.0, y: 0.0 },
                Point { x: 1.0, y: 1.0 },
                Point { x: 0.0, y: 1.0 },
            ],
            CHAIKIN_CORNER_SPAN_MM,
        );
        assert_eq!(tiny.len(), 4, "no support point on a 1 mm edge");
    }

    #[test]
    fn three_chaikin_iterations_quadruple_the_point_count_each_time() {
        let sup = add_chaikin_support_points(&rect(), CHAIKIN_CORNER_SPAN_MM);
        assert_eq!(sup.len(), 12);
        let one = chaikin_smooth(&sup, 1);
        assert_eq!(one.len(), 24);
        let three = chaikin_smooth(&sup, 3);
        assert_eq!(three.len(), 96);
        assert!(
            three
                .iter()
                .all(|p| p.x.abs() <= 20.0001 && p.y.abs() <= 10.0001)
        );
    }

    #[test]
    fn smoothing_a_rectangle_gives_a_sixteen_point_rounded_ring() {
        let out = smooth_ring(&rect(), 0.5);
        let expected = [
            (-19.125, -10.0),
            (19.125, -10.0),
            (19.5312, -9.9062),
            (19.8125, -9.6875),
            (20.0, -9.125),
            (20.0, 9.125),
            (19.9062, 9.5312),
            (19.6875, 9.8125),
            (19.125, 10.0),
            (-19.125, 10.0),
            (-19.5312, 9.9062),
            (-19.8125, 9.6875),
            (-20.0, 9.125),
            (-20.0, -9.125),
            (-19.8125, -9.6875),
            (-19.5312, -9.9062),
        ];
        assert_eq!(out.len(), expected.len());
        for p in &out {
            let nearest = expected
                .iter()
                .map(|(x, y)| ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min);
            assert!(
                nearest < 1e-3,
                "point {p:?} is {nearest} from the rounded ring"
            );
        }
        for (x, y) in expected {
            let nearest = out
                .iter()
                .map(|p| ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min);
            assert!(nearest < 1e-3, "ring point ({x}, {y}) is missing");
        }
    }

    #[test]
    fn the_smoothed_outline_keeps_its_bounding_box() {
        let out = smooth_ring(&rect(), 0.5);
        let min_x = out.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = out.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        assert!((min_x + 20.0).abs() < 1e-9);
        assert!((max_x - 20.0).abs() < 1e-9);
    }

    #[test]
    fn a_ring_with_fewer_than_four_points_is_not_smoothed() {
        let tri = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 10.0, y: 0.0 },
            Point { x: 0.0, y: 10.0 },
        ];
        assert_eq!(smooth_ring(&tri, 0.5), tri);
    }

    #[test]
    fn a_higher_level_leaves_fewer_points_on_a_noisy_ring() {
        // a 40 x 20 rectangle whose edge carries 1 mm sawtooth steps
        let mut noisy = Vec::new();
        for i in 0..40 {
            noisy.push(Point {
                x: -20.0 + i as f64,
                y: -10.0 + if i % 2 == 0 { 0.0 } else { 1.0 },
            });
        }
        for i in 0..20 {
            noisy.push(Point {
                x: 20.0 - if i % 2 == 0 { 0.0 } else { 1.0 },
                y: -10.0 + i as f64,
            });
        }
        for i in 0..40 {
            noisy.push(Point {
                x: 20.0 - i as f64,
                y: 10.0 - if i % 2 == 0 { 0.0 } else { 1.0 },
            });
        }
        for i in 0..20 {
            noisy.push(Point {
                x: -20.0 + if i % 2 == 0 { 0.0 } else { 1.0 },
                y: 10.0 - i as f64,
            });
        }
        let low = smooth_ring(&noisy, 0.0);
        let high = smooth_ring(&noisy, 1.0);
        assert!(
            high.len() < low.len(),
            "level 1 has {} points, level 0 has {}",
            high.len(),
            low.len()
        );
    }

    #[test]
    fn prepare_outline_smooths_or_keeps_the_vertices_exactly() {
        let outline = rect();
        let smoothed = prepare_outline(&outline, true, 0.5);
        assert_eq!(smoothed.len(), 16);
        // not smoothed: the 4-point rectangle survives simplify(0.3) untouched
        let sharp = prepare_outline(&outline, false, 0.5);
        assert_eq!(sharp.len(), 4);
        // and a longer ring is kept vertex for vertex, never reduced a second time
        let ring: Vec<Point> = (0..20)
            .map(|i| Point {
                x: (i as f64 * 0.9).cos() * 10.0,
                y: (i as f64 * 0.9).sin() * 10.0,
            })
            .collect();
        assert_eq!(prepare_outline(&ring, false, 0.5), ring);
    }
}
