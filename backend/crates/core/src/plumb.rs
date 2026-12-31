//! Straighten a traced outline's long axis onto the nearer of horizontal and vertical.
//!
//! A tool lies on the paper at whatever angle the photo caught it, so the traced ring and the
//! whole-tool rules that name a long axis (the thickness profile's default axis, tip and back)
//! point at a tilted line. The estimator is the **area second moments** of the filled ring
//! (shoelace, holes subtracted): the principal axis of the area covariance, turned so the
//! angle is the smaller of the two to horizontal or vertical (correction in (−45°, 45°]).
//!
//! Pure geometry on `Point` rings: no model, no kernel, no I/O.

use crate::Point;

/// An outline whose axis ratio is below this has no long axis worth straightening: a square
/// or a disc has none, so any rotation would be noise.
pub const MIN_AXIS_RATIO: f64 = 1.1;

/// The plumb rotation for a ring and its holes, in degrees (y-down frame, clockwise positive
/// on screen): the correction that brings the long axis onto the nearer of the axes. `0.0`
/// when the ring is round (axis ratio below `MIN_AXIS_RATIO`).
pub fn plumb_rotation(ring: &[Point], holes: &[Vec<Point>]) -> f64 {
    let Some((angle_deg, ratio)) = principal_axis(ring, holes) else {
        return 0.0;
    };
    if ratio < MIN_AXIS_RATIO {
        return 0.0;
    }
    // the nearer axis: at most 45 degrees either way
    let mut a = angle_deg.rem_euclid(180.0);
    if a > 90.0 {
        a -= 180.0;
    }
    // correction is the negative of the tilt; at exactly 45 the two choices tie, take +45
    let mut corr = -a;
    if corr > 45.0 {
        corr -= 90.0;
    } else if corr <= -45.0 {
        corr += 90.0;
    }
    corr
}

/// The principal axis of the filled ring, in degrees, and the axis ratio sqrt(l1/l2) of the
/// area covariance. `None` when the ring encloses no area.
fn principal_axis(ring: &[Point], holes: &[Vec<Point>]) -> Option<(f64, f64)> {
    let mut area = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    let mut ix = 0.0;
    let mut iy = 0.0;
    let mut ixy = 0.0;
    // Shoelace moments of each ring: second moments about the origin, then shifted to the
    // centroid. Holes subtract, so each hole ring enters with the opposite sign.
    for (k, pts) in std::iter::once(ring)
        .chain(holes.iter().map(|h| h.as_slice()))
        .enumerate()
    {
        let sign = if k == 0 { 1.0 } else { -1.0 };
        if pts.len() < 3 {
            continue;
        }
        for i in 0..pts.len() {
            let p = pts[i];
            let q = pts[(i + 1) % pts.len()];
            let cross = p.x * q.y - q.x * p.y;
            area += sign * cross;
            cx += sign * cross * (p.x + q.x);
            cy += sign * cross * (p.y + q.y);
            ix += sign * cross * (p.x * p.x + p.x * q.x + q.x * q.x);
            iy += sign * cross * (p.y * p.y + p.y * q.y + q.y * q.y);
            ixy += sign * cross * (2.0 * p.x * p.y + p.x * q.y + q.x * p.y + 2.0 * q.x * q.y);
        }
    }
    if area.abs() < 1e-9 {
        return None;
    }
    let a = area / 2.0;
    let cx = cx / (6.0 * a);
    let cy = cy / (6.0 * a);
    // second moments about the centroid (a winding flip negates every sum, so normalise:
    // the covariance is positive semi-definite for either winding)
    let orient = if a < 0.0 { -1.0 } else { 1.0 };
    let sec_xx = orient * (ix / 12.0 - a * cx * cx);
    let sec_yy = orient * (iy / 12.0 - a * cy * cy);
    let prod = orient * (ixy / 24.0 - a * cx * cy);
    // theta is the covariance's major-axis direction; with the shoelace sums above sec_xx is
    // the moment about the y axis (∫x²) and sec_yy about the x axis (∫y²)
    let theta = 0.5 * (2.0 * prod).atan2(sec_xx - sec_yy);
    let mid = (sec_xx + sec_yy) / 2.0;
    let dv = (((sec_xx - sec_yy) / 2.0).powi(2) + prod * prod).sqrt();
    let l1 = mid + dv;
    let l2 = mid - dv;
    if l1 <= 0.0 || l2 <= 0.0 {
        return None;
    }
    let ratio = (l1 / l2).sqrt();
    Some((theta.to_degrees(), ratio))
}

/// Rotate a point about the origin by `deg` degrees in a y-down frame (`rotate_point(p, deg)`
/// takes the +x axis to `(cos deg, sin deg)`).
pub fn rotate_point(p: Point, deg: f64) -> Point {
    let t = deg.to_radians();
    let (s, c) = (t.sin(), t.cos());
    Point {
        x: p.x * c - p.y * s,
        y: p.x * s + p.y * c,
    }
}

/// A rotation of the outline's frame: turn about `centre`, then shift so the turned ring's
/// bounding box is centred on the origin again — the frame a stored outline lives in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTurn {
    /// The point the rotation turns about (the ring's bounding-box centre).
    pub centre: Point,
    /// The angle turned, degrees in the y-down frame (positive turns clockwise on screen).
    pub deg: f64,
    /// The shift that puts the turned ring's bounding box back on the origin.
    pub shift: Point,
}

impl FrameTurn {
    /// Where a point of the frame lands after the turn.
    pub fn apply(&self, p: Point) -> Point {
        let r = rotate_point(
            Point {
                x: p.x - self.centre.x,
                y: p.y - self.centre.y,
            },
            self.deg,
        );
        Point {
            x: r.x + self.centre.x + self.shift.x,
            y: r.y + self.centre.y + self.shift.y,
        }
    }
}

/// The centre of a ring's axis-aligned bounding box; the origin for an empty ring.
fn box_centre(ring: &[Point]) -> Point {
    if ring.is_empty() {
        return Point { x: 0.0, y: 0.0 };
    }
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in ring {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    Point {
        x: (min_x + max_x) / 2.0,
        y: (min_y + max_y) / 2.0,
    }
}

/// The frame turn that rotates a ring by `deg` degrees about its bounding-box centre.
pub fn frame_turn(ring: &[Point], deg: f64) -> FrameTurn {
    let centre = box_centre(ring);
    let turned: Vec<Point> = ring
        .iter()
        .map(|p| {
            let r = rotate_point(
                Point {
                    x: p.x - centre.x,
                    y: p.y - centre.y,
                },
                deg,
            );
            Point {
                x: r.x + centre.x,
                y: r.y + centre.y,
            }
        })
        .collect();
    let after = box_centre(&turned);
    FrameTurn {
        centre,
        deg,
        shift: Point {
            x: -after.x,
            y: -after.y,
        },
    }
}

/// The frame turn that straightens a ring: its long axis onto the nearer of horizontal and
/// vertical. `None` when there is nothing to do — already plumb, or no long axis at all.
pub fn straighten_turn(ring: &[Point], holes: &[Vec<Point>]) -> Option<FrameTurn> {
    let deg = plumb_rotation(ring, holes);
    if deg == 0.0 {
        return None;
    }
    Some(frame_turn(ring, deg))
}

/// Turn a ring and its hole rings by a frame turn.
pub fn turn_ring(
    ring: &[Point],
    holes: &[Vec<Point>],
    turn: &FrameTurn,
) -> (Vec<Point>, Vec<Vec<Point>>) {
    let r = ring.iter().map(|p| turn.apply(*p)).collect();
    let h = holes
        .iter()
        .map(|hole| hole.iter().map(|p| turn.apply(*p)).collect())
        .collect();
    (r, h)
}

/// Turn a finger hole with its outline: the centre turns and the hole's own rotation adds
/// the angle, so a slot stays square to the tool it lifts.
pub fn turn_cut(cut: &crate::Cut, turn: &FrameTurn) -> crate::Cut {
    let p = turn.apply(Point { x: cut.x, y: cut.y });
    crate::Cut {
        x: p.x,
        y: p.y,
        rotation: cut.rotation + turn.deg,
        ..cut.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f64, h: f64, tilt_deg: f64) -> Vec<Point> {
        let base = vec![
            Point {
                x: -w / 2.0,
                y: -h / 2.0,
            },
            Point {
                x: w / 2.0,
                y: -h / 2.0,
            },
            Point {
                x: w / 2.0,
                y: h / 2.0,
            },
            Point {
                x: -w / 2.0,
                y: h / 2.0,
            },
        ];
        base.into_iter()
            .map(|p| rotate_point(p, tilt_deg))
            .collect()
    }

    #[test]
    fn a_tilted_rectangle_reports_its_tilt() {
        // a 100 x 20 bar tilted +20 degrees: the correction is -20 (back to flat)
        let r = plumb_rotation(&rect(100.0, 20.0, 20.0), &[]);
        assert!((r - -20.0).abs() < 0.01, "got {r}");
    }

    #[test]
    fn a_bar_far_from_the_axis_turns_the_short_way() {
        // an axis 60 degrees from +x turns +30, not -60: the nearer of horizontal and vertical
        let r = plumb_rotation(&rect(100.0, 20.0, 60.0), &[]);
        assert!((r - 30.0).abs() < 0.01, "got {r}");
    }

    #[test]
    fn a_flat_bar_is_already_plumb() {
        let r = plumb_rotation(&rect(100.0, 20.0, 0.0), &[]);
        assert!(r.abs() < 0.01, "got {r}");
    }

    #[test]
    fn a_square_has_no_plumb_rotation() {
        let r = plumb_rotation(&rect(40.0, 40.0, 12.0), &[]);
        assert_eq!(r, 0.0, "a square has no long axis: got {r}");
    }

    #[test]
    fn holes_are_subtracted_from_the_area() {
        // an off-centre square hole near the left end of a horizontal bar pulls the principal
        // axis a little; subtracted, the ring stays near horizontal
        let bar = rect(100.0, 20.0, 0.0);
        let hole: Vec<Point> = vec![
            Point { x: -45.0, y: -8.0 },
            Point { x: -35.0, y: -8.0 },
            Point { x: -35.0, y: 2.0 },
            Point { x: -45.0, y: 2.0 },
        ];
        let r = plumb_rotation(&bar, &[hole]);
        assert!(
            r.abs() < 5.0,
            "hole pulls the axis a little, not over: got {r}"
        );
    }

    #[test]
    fn the_rotation_straightens_with_its_own_sign() {
        // rotating the tilted ring by the reported angle puts its long axis back on an axis
        let tilted = rect(100.0, 20.0, 20.0);
        let r = plumb_rotation(&tilted, &[]);
        let fixed: Vec<Point> = tilted.iter().map(|p| rotate_point(*p, r)).collect();
        let again = plumb_rotation(&fixed, &[]);
        assert!(
            again.abs() < 0.01,
            "after the correction the ring is plumb: got {again}"
        );
    }

    fn spans(ring: &[Point]) -> (f64, f64) {
        let xs: Vec<f64> = ring.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = ring.iter().map(|p| p.y).collect();
        let w = xs.iter().cloned().fold(f64::MIN, f64::max)
            - xs.iter().cloned().fold(f64::MAX, f64::min);
        let h = ys.iter().cloned().fold(f64::MIN, f64::max)
            - ys.iter().cloned().fold(f64::MAX, f64::min);
        (w, h)
    }

    #[test]
    fn a_quarter_turn_swaps_a_bars_sides() {
        let bar = rect(100.0, 20.0, 0.0);
        let turn = frame_turn(&bar, 90.0);
        let (turned, _) = turn_ring(&bar, &[], &turn);
        let (w, h) = spans(&turned);
        assert!(
            (w - 20.0).abs() < 1e-9 && (h - 100.0).abs() < 1e-9,
            "{w} x {h}"
        );
    }

    #[test]
    fn a_turn_keeps_the_ring_centred_on_its_box() {
        let bar = rect(100.0, 20.0, 20.0);
        let turn = frame_turn(&bar, 7.0);
        let (turned, _) = turn_ring(&bar, &[], &turn);
        let c = box_centre(&turned);
        assert!(
            c.x.abs() < 1e-9 && c.y.abs() < 1e-9,
            "box centre {},{}",
            c.x,
            c.y
        );
    }

    #[test]
    fn straightening_turns_a_tilted_ring_onto_the_axis() {
        let tilted = rect(100.0, 20.0, 20.0);
        let turn = straighten_turn(&tilted, &[]).expect("a bar has a long axis");
        assert!((turn.deg + 20.0).abs() < 0.01, "turned {}", turn.deg);
        let (ring, _) = turn_ring(&tilted, &[], &turn);
        let again = plumb_rotation(&ring, &[]);
        assert!(again.abs() < 0.01, "plumb after the turn: {again}");
    }

    #[test]
    fn a_square_has_nothing_to_straighten() {
        assert!(straighten_turn(&rect(40.0, 40.0, 12.0), &[]).is_none());
    }

    #[test]
    fn a_plumb_ring_has_nothing_to_straighten() {
        assert!(straighten_turn(&rect(100.0, 20.0, 0.0), &[]).is_none());
    }

    #[test]
    fn a_turned_hole_rides_with_its_outline() {
        let bar = rect(100.0, 20.0, 0.0);
        let turn = frame_turn(&bar, 90.0);
        let cut = crate::Cut {
            x: 10.0,
            y: 0.0,
            radius: 4.0,
            shape: crate::CutShape::Circle,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
            pinned_to: None,
            group: None,
        };
        let t = turn_cut(&cut, &turn);
        assert!(
            t.x.abs() < 1e-9 && (t.y - 10.0).abs() < 1e-9,
            "at {},{}",
            t.x,
            t.y
        );
        assert!((t.rotation - 90.0).abs() < 1e-9, "rotation {}", t.rotation);
    }
}
