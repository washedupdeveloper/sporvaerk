//! Mirror symmetry for a traced outline.
//!
//! A hand tool such as pliers is mirror-symmetric, but a photo trace is not: perspective, a
//! one-sided highlight or a cast shadow make one half wider than the other. The rule here
//! fits the outline's mirror axis (its principal axis, refined by a local search that
//! maximises the outline's self-mirror IoU), splits the ring at the axis, averages the two
//! halves and mirrors the average. No model, no kernel: pure geometry on `Point` rings.
//!
//! The caller's vertex rule runs on the averaged half before it is mirrored, so the reduced
//! ring is exactly symmetric.

use crate::Point;
use serde::{Deserialize, Serialize};

/// Points each half is resampled to before averaging.
pub const HALF_SAMPLES: usize = 300;
/// The smallest ring the rule acts on: a triangle is the least that can be split.
pub const MIN_SYMMETRY_POINTS: usize = 4;
/// The refinement search: angle half-width (degrees) around the principal axis.
const AXIS_ANGLE_SPAN_DEG: f64 = 6.0;
/// The refinement search: offset half-width (mm) across the principal axis.
const AXIS_OFFSET_SPAN_MM: f64 = 2.0;
/// The refinement search: angle step (degrees).
const AXIS_ANGLE_STEP_DEG: f64 = 0.25;
/// The refinement search: offset step (mm).
const AXIS_OFFSET_STEP_MM: f64 = 0.1;

/// Why a ring could not be enforced symmetric.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymmetryError {
    /// The ring is too short to split.
    TooShort,
    /// The ring does not cross its fitted axis exactly twice.
    NoAxis,
}

impl std::fmt::Display for SymmetryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SymmetryError::TooShort => {
                write!(f, "the outline has too few points to make symmetric")
            }
            SymmetryError::NoAxis => write!(
                f,
                "the outline cannot be made symmetric: it does not cross its axis exactly twice"
            ),
        }
    }
}

impl std::error::Error for SymmetryError {}

/// The mirror axis the fit chose and the outline's symmetry before enforcement.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SymmetryInfo {
    /// The mirror axis direction, degrees from +x (the line through `through` along this angle).
    pub angle_deg: f64,
    /// A point the axis passes through.
    pub through: [f64; 2],
    /// The ring's self-mirror IoU before enforcement, 0..1 (1 is perfectly symmetric).
    pub score: f64,
}

/// The enforced ring and the axis it was enforced about.
#[derive(Clone, Debug)]
pub struct Symmetrized {
    /// The symmetric ring in millimetres, in the same frame as the input.
    pub ring: Vec<Point>,
    /// The fitted axis and the input's score.
    pub info: SymmetryInfo,
}

/// A mirror axis: the line through `through` at `angle_deg` (degrees from +x).
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub angle_deg: f64,
    pub through: [f64; 2],
}

impl Axis {
    /// The direction along the axis.
    fn along(&self) -> (f64, f64) {
        let t = self.angle_deg.to_radians();
        (t.cos(), t.sin())
    }

    /// The unit normal across the axis.
    fn normal(&self) -> (f64, f64) {
        let (dx, dy) = self.along();
        (-dy, dx)
    }

    /// The axis frame: x across the axis, y along it.
    pub fn to_frame(&self, p: Point) -> Point {
        let (ax, ay) = self.along();
        let (nx, ny) = self.normal();
        let rx = p.x - self.through[0];
        let ry = p.y - self.through[1];
        Point {
            x: rx * nx + ry * ny,
            y: rx * ax + ry * ay,
        }
    }

    /// The inverse of `to_frame`.
    pub fn from_frame(&self, p: Point) -> Point {
        let (ax, ay) = self.along();
        let (nx, ny) = self.normal();
        Point {
            x: self.through[0] + p.x * nx + p.y * ax,
            y: self.through[1] + p.x * ny + p.y * ay,
        }
    }
}

/// Enforce mirror symmetry on a closed ring: fit the axis, split, average the halves, mirror.
/// `shape` reduces the averaged half (an open line whose two ends lie on the axis).
pub fn enforce_symmetry(
    ring: &[Point],
    shape: impl Fn(&[Point]) -> Vec<Point>,
) -> Result<Symmetrized, SymmetryError> {
    if ring.len() < MIN_SYMMETRY_POINTS {
        return Err(SymmetryError::TooShort);
    }
    let (axis, score) = fit_axis(ring);
    // everything below happens in the axis frame: x across (0 on the axis), y along
    let q: Vec<Point> = ring.iter().map(|p| axis.to_frame(*p)).collect();
    let (a, b) = split_at_axis(&q).ok_or(SymmetryError::NoAxis)?;
    let closed = close_with_mirror(&shape(&average_halves(&a, &b)));
    Ok(Symmetrized {
        ring: closed.iter().map(|p| axis.from_frame(*p)).collect(),
        info: SymmetryInfo {
            angle_deg: axis.angle_deg,
            through: axis.through,
            score,
        },
    })
}

/// The outline's self-mirror IoU about a given axis: how symmetric it already is.
pub fn self_mirror_iou(ring: &[Point], axis: &Axis) -> f64 {
    let m: Vec<Point> = ring
        .iter()
        .map(|p| {
            let q = axis.to_frame(*p);
            axis.from_frame(Point { x: -q.x, y: q.y })
        })
        .collect();
    ring_iou(ring, &m)
}

/// The self-mirror IoU of a ring about its own fitted axis, 0..1 — the score the API reports.
pub fn symmetry_score(ring: &[Point]) -> f64 {
    if ring.len() < MIN_SYMMETRY_POINTS {
        return 0.0;
    }
    fit_axis(ring).1
}

/// Fit the mirror axis: the ring's principal axis, refined by searching angle and offset for
/// the highest self-mirror IoU. Returns the axis and the score at it.
fn fit_axis(ring: &[Point]) -> (Axis, f64) {
    let c = centroid(ring);
    let base_angle = principal_angle(ring, c);
    let mut best = Axis {
        angle_deg: base_angle,
        through: [c.x, c.y],
    };
    let mut best_score = self_mirror_iou(ring, &best);
    let n_a = (2.0 * AXIS_ANGLE_SPAN_DEG / AXIS_ANGLE_STEP_DEG).round() as i32;
    let n_o = (2.0 * AXIS_OFFSET_SPAN_MM / AXIS_OFFSET_STEP_MM).round() as i32;
    for ia in 0..=n_a {
        let angle = base_angle + -AXIS_ANGLE_SPAN_DEG + ia as f64 * AXIS_ANGLE_STEP_DEG;
        // the axis is the normal line; its normal vector points across it
        let t = angle.to_radians();
        let (nx, ny) = (-t.sin(), t.cos());
        let base = c.x * nx + c.y * ny;
        for io in 0..=n_o {
            let shift = base + -AXIS_OFFSET_SPAN_MM + io as f64 * AXIS_OFFSET_STEP_MM;
            let axis = Axis {
                angle_deg: angle,
                through: [nx * shift, ny * shift],
            };
            let s = self_mirror_iou(ring, &axis);
            if s > best_score {
                best_score = s;
                best = axis;
            }
        }
    }
    (best, best_score)
}

fn centroid(ring: &[Point]) -> Point {
    let n = ring.len() as f64;
    let sx: f64 = ring.iter().map(|p| p.x).sum();
    let sy: f64 = ring.iter().map(|p| p.y).sum();
    Point {
        x: sx / n,
        y: sy / n,
    }
}

/// The principal (longest) axis of the ring through its centroid, degrees from +x.
fn principal_angle(ring: &[Point], c: Point) -> f64 {
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for p in ring {
        let dx = p.x - c.x;
        let dy = p.y - c.y;
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    (0.5 * (2.0 * sxy).atan2(sxx - syy)).to_degrees()
}

/// Split the ring at the axis (in the axis frame, x = 0): returns the two halves, each
/// running from the first crossing to the second, with the exact crossing points as
/// endpoints. `a` lies on the x >= 0 side. `None` unless the ring crosses the axis twice.
fn split_at_axis(q: &[Point]) -> Option<(Vec<Point>, Vec<Point>)> {
    let n = q.len();
    let mut crossings: Vec<(usize, Point)> = Vec::new();
    for i in 0..n {
        let a = q[i].x;
        let b = q[(i + 1) % n].x;
        if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
            let t = a / (a - b);
            let p = q[i];
            let r = q[(i + 1) % n];
            crossings.push((
                i,
                Point {
                    x: 0.0,
                    y: p.y + (r.y - p.y) * t,
                },
            ));
        }
    }
    if crossings.len() != 2 {
        return None;
    }
    let (i1, c1) = crossings[0];
    let (i2, c2) = crossings[1];

    // the vertices strictly after the start crossing's edge, through the end edge's start
    // vertex inclusive: the corner before the end crossing belongs to the chain
    let forward = |start: usize, end: usize| -> Vec<Point> {
        let mut out = Vec::new();
        let mut k = (start + 1) % n;
        loop {
            out.push(q[k]);
            if k == end {
                break;
            }
            k = (k + 1) % n;
        }
        out
    };

    let mut a = Vec::with_capacity(n);
    a.push(c1);
    a.extend(forward(i1, i2));
    a.push(c2);

    let mut b = Vec::with_capacity(n);
    b.push(c1);
    for p in forward(i2, i1).into_iter().rev() {
        b.push(p);
    }
    b.push(c2);

    if a[a.len() / 2].x < 0.0 {
        Some((b, a))
    } else {
        Some((a, b))
    }
}

/// Resample an open polyline to `count` points equally spaced by arc length.
fn resample(points: &[Point], count: usize) -> Vec<Point> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let mut cumulative = Vec::with_capacity(points.len());
    cumulative.push(0.0);
    for i in 1..points.len() {
        let dx = points[i].x - points[i - 1].x;
        let dy = points[i].y - points[i - 1].y;
        cumulative.push(cumulative[i - 1] + (dx * dx + dy * dy).sqrt());
    }
    let total = *cumulative.last().unwrap_or(&0.0);
    if total <= 0.0 {
        return vec![points[0]; count];
    }
    let mut out = Vec::with_capacity(count);
    let mut k = 0usize;
    for j in 0..count {
        let s = total * j as f64 / (count - 1) as f64;
        while k + 1 < points.len() && cumulative[k + 1] < s {
            k += 1;
        }
        if k + 1 >= points.len() {
            out.push(points[points.len() - 1]);
            continue;
        }
        let span = cumulative[k + 1] - cumulative[k];
        let t = if span > 0.0 {
            (s - cumulative[k]) / span
        } else {
            0.0
        };
        out.push(Point {
            x: points[k].x + (points[k + 1].x - points[k].x) * t,
            y: points[k].y + (points[k + 1].y - points[k].y) * t,
        });
    }
    out
}

/// Average the two halves: both resampled to `HALF_SAMPLES` points, `b` mirrored onto the
/// x >= 0 side, then the two blended. Both run from the same crossing to the same crossing,
/// so the endpoints stay on the axis (x = 0) after the blend.
fn average_halves(a: &[Point], b: &[Point]) -> Vec<Point> {
    let ra = resample(a, HALF_SAMPLES);
    let rb = resample(b, HALF_SAMPLES);
    let mut out = Vec::with_capacity(HALF_SAMPLES);
    for (j, (p, q)) in ra.iter().zip(rb.iter()).enumerate() {
        // b lies on the negative side: mirror it across x = 0
        let qx = -q.x;
        let mut x = (p.x + qx) / 2.0;
        // the two shared crossings are the axis endpoints: pin them exactly
        if j == 0 || j == HALF_SAMPLES - 1 {
            x = 0.0;
        }
        out.push(Point {
            x,
            y: (p.y + q.y) / 2.0,
        });
    }
    out
}

/// Close a half (running crossing1 -> crossing2 on x >= 0) into a ring by appending its
/// mirror across x = 0, without repeating the two shared endpoints.
fn close_with_mirror(half: &[Point]) -> Vec<Point> {
    let mut out = Vec::with_capacity(half.len() * 2);
    out.extend_from_slice(half);
    for p in half.iter().rev().skip(1).take(half.len().saturating_sub(2)) {
        out.push(Point { x: -p.x, y: p.y });
    }
    out
}

/// The area of a closed ring (shoelace), absolute.
#[allow(dead_code)]
fn ring_area(ring: &[Point]) -> f64 {
    let mut s = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        s += a.x * b.y - b.x * a.y;
    }
    (s / 2.0).abs()
}

/// Intersection-over-union of two closed rings: rasterise both to a grid and count.
fn ring_iou(a: &[Point], b: &[Point]) -> f64 {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in a.iter().chain(b.iter()) {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    if max_x <= min_x || max_y <= min_y {
        return 0.0;
    }
    let cell = ((max_x - min_x) * (max_y - min_y) / 40_000.0).sqrt();
    let w = (((max_x - min_x) / cell).ceil() as usize + 1).max(1);
    let h = (((max_y - min_y) / cell).ceil() as usize + 1).max(1);
    let mask = |ring: &[Point]| -> Vec<bool> {
        let mut m = vec![false; w * h];
        for row in 0..h {
            let y = min_y + (row as f64 + 0.5) * cell;
            let mut xs: Vec<f64> = Vec::new();
            for i in 0..ring.len() {
                let p = ring[i];
                let q = ring[(i + 1) % ring.len()];
                if (p.y <= y && q.y > y) || (q.y <= y && p.y > y) {
                    let t = (y - p.y) / (q.y - p.y);
                    xs.push(p.x + (q.x - p.x) * t);
                }
            }
            xs.sort_by(|u, v| u.partial_cmp(v).unwrap_or(std::cmp::Ordering::Equal));
            let mut k = 0;
            while k + 1 < xs.len() {
                let c0 = ((xs[k] - min_x) / cell).ceil() as isize;
                let c1 = ((xs[k + 1] - min_x) / cell).ceil() as isize;
                for col in c0.max(0)..c1.min(w as isize) {
                    m[row * w + col as usize] = true;
                }
                k += 2;
            }
        }
        m
    };
    let ma = mask(a);
    let mb = mask(b);
    let mut inter = 0usize;
    let mut union = 0usize;
    for i in 0..ma.len() {
        if ma[i] && mb[i] {
            inter += 1;
        }
        if ma[i] || mb[i] {
            union += 1;
        }
    }
    if union == 0 {
        0.0
    } else {
        inter as f64 / union as f64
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

    /// The ring's mirror about the axis the fit reported is the ring itself.
    fn mirror_ok(ring: &[Point], info: &SymmetryInfo, tol: f64) -> bool {
        let axis = Axis {
            angle_deg: info.angle_deg,
            through: info.through,
        };
        let m: Vec<Point> = ring
            .iter()
            .map(|p| {
                let q = axis.to_frame(*p);
                axis.from_frame(Point { x: -q.x, y: q.y })
            })
            .collect();
        m.iter().all(|q| {
            ring.iter()
                .map(|p| ((p.x - q.x).powi(2) + (p.y - q.y).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min)
                < tol
        })
    }

    #[test]
    fn a_symmetric_rectangle_is_already_its_own_mirror() {
        let r = rect();
        let out = enforce_symmetry(&r, <[Point]>::to_vec).expect("a rectangle has an axis");
        assert!(
            (out.info.score - 1.0).abs() < 0.01,
            "score {}",
            out.info.score
        );
        assert!(mirror_ok(&out.ring, &out.info, 1e-3), "symmetric");
        let a0 = ring_area(&r);
        let a1 = ring_area(&out.ring);
        assert!((a1 - a0).abs() / a0 < 0.01, "area {a1} vs {a0}");
    }

    #[test]
    fn an_asymmetric_ring_becomes_symmetric_and_keeps_its_area() {
        // a 100 x 40 ring whose right side carries a 2 mm bump, off the axis so the split is
        // well defined (a vertex sitting exactly on the axis would leave no edge to cross it)
        let r = vec![
            Point { x: -50.0, y: -20.0 },
            Point { x: 50.0, y: -20.0 },
            Point { x: 50.0, y: -12.0 },
            Point { x: 52.0, y: -8.0 },
            Point { x: 50.0, y: -4.0 },
            Point { x: 50.0, y: 20.0 },
            Point { x: -50.0, y: 20.0 },
        ];
        let out = enforce_symmetry(&r, <[Point]>::to_vec).expect("axis");
        assert!(out.info.score < 0.99, "score {}", out.info.score);
        assert!(mirror_ok(&out.ring, &out.info, 1e-3), "symmetric after");
        let a0 = ring_area(&r);
        let a1 = ring_area(&out.ring);
        assert!((a1 - a0).abs() / a0 < 0.01, "area {a1} vs {a0}");
        // averaging halves the bump: the right edge reaches 51 mm, not 52
        let max_x = out
            .ring
            .iter()
            .map(|p| p.x)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (max_x - 51.0).abs() < 0.2,
            "the bump is averaged to 51 mm, got {max_x}"
        );
    }

    #[test]
    fn the_axis_is_recovered_from_a_tilted_ring() {
        let th = 20f64.to_radians();
        let (c, s) = (th.cos(), th.sin());
        let tilted: Vec<Point> = rect()
            .iter()
            .map(|p| Point {
                x: p.x * c - p.y * s + 3.0,
                y: p.x * s + p.y * c + 4.0,
            })
            .collect();
        let out = enforce_symmetry(&tilted, <[Point]>::to_vec).expect("axis");
        let d = ((out.info.angle_deg - 20.0 + 90.0).rem_euclid(180.0)) - 90.0;
        assert!(d.abs() < 0.5, "angle {} wanted 20", out.info.angle_deg);
    }

    #[test]
    fn a_ring_that_crosses_its_axis_four_times_cannot_be_split() {
        // a C-shape opening right, in axis-frame coordinates (the axis is x = 0): the line
        // crosses the ring four times, so it does not split it into two halves
        let c = vec![
            Point { x: -10.0, y: -10.0 },
            Point { x: 10.0, y: -10.0 },
            Point { x: 10.0, y: -2.0 },
            Point { x: -5.0, y: -2.0 },
            Point { x: -5.0, y: 2.0 },
            Point { x: 10.0, y: 2.0 },
            Point { x: 10.0, y: 10.0 },
            Point { x: -10.0, y: 10.0 },
        ];
        assert!(split_at_axis(&c).is_none(), "four crossings: no split");
        // a rectangle does split
        let r = vec![
            Point { x: -10.0, y: -20.0 },
            Point { x: 10.0, y: -20.0 },
            Point { x: 10.0, y: 20.0 },
            Point { x: -10.0, y: 20.0 },
        ];
        let (a, b) = split_at_axis(&r).expect("a rectangle splits");
        assert_eq!(a.len() + b.len(), 8, "each chain carries its two crossings");
        assert!(a.iter().all(|p| p.x >= -1e-9), "a on the positive side");
        assert!(b.iter().all(|p| p.x <= 1e-9), "b on the negative side");
    }

    #[test]
    fn too_few_points_is_refused() {
        let r = vec![Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y: 0.0 }];
        assert_eq!(
            enforce_symmetry(&r, <[Point]>::to_vec).err(),
            Some(SymmetryError::TooShort)
        );
    }

    #[test]
    fn the_score_of_a_symmetric_ring_is_one() {
        let s = symmetry_score(&rect());
        assert!(s > 0.99, "score {s}");
    }
}
