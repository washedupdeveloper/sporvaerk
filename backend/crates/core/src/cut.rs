//! Cut vocabulary: what a scoop is, independent of how it is cut.
//!
//! One classification for every scoop a bin carries — a tool's finger hole and a bin-level
//! channel are the same thing (`Cut`), so there is no second shape enum anywhere. The shape
//! family is not seven cases: an outline is always a rounded rectangle, and a circle, a
//! square, a stadium and a rounded square are that one vehicle with different footprints and
//! corner radii. Only the filleted rectangle differs, and only in depth (its fillet is an
//! x/z profile, not a plan radius).
//!
//! Tessellation is a tolerance, not a segment count: a curve is approximated so no chord is
//! more than `CURVE_TOLERANCE_MM` off the true arc, whatever the radius.

use serde::{Deserialize, Serialize};

/// What a cut shape is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutShape {
    /// A ball dish: a sphere lowered so its bottom sits on the pocket floor.
    #[default]
    Circle,
    /// A drilled hole: a straight cylinder of the cut's radius.
    Cylinder,
    /// A square of side `2 * radius`.
    Square,
    /// A rectangle of `width` × `height` (each defaulting to `2 * radius`).
    Rectangle,
    /// A rectangle whose bottom corners are filleted in depth, extruded along its length.
    FilletedRectangle,
    /// A capsule: a rounded rectangle whose corner radius is half its short side.
    Stadium,
    /// A rounded rectangle whose corner radius defaults to 20 % of its short side.
    RoundedSquare,
}

/// The plan outline of a cut: a rounded rectangle, the single outline primitive. A circle is
/// the case `width = height = 2r, corner_radius = r`; a stadium is
/// `corner_radius = min(width, height) / 2`; a square is `corner_radius = 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanOutline {
    pub width: f64,
    pub height: f64,
    pub corner_radius: f64,
}

impl CutShape {
    /// Whether the shape is a volume cut (a ball dish, a drill) rather than an extruded plan
    /// outline.
    pub fn is_volumetric(self) -> bool {
        matches!(self, CutShape::Circle | CutShape::Cylinder)
    }

    /// Whether the shape's fillet lives in depth (the filleted rectangle) rather than in plan.
    pub fn is_depth_filleted(self) -> bool {
        matches!(self, CutShape::FilletedRectangle)
    }

    /// The plan outline this shape cuts in the bin plane, or None when the shape is a volume
    /// and has no plan outline of its own.
    ///
    /// One rule for the whole outline family: a square is a rounded rectangle with a zero
    /// radius, a stadium one with radius half the short side, and a rounded square one with
    /// radius 20 % of the short side (or the given corner radius).
    pub fn plan_outline(
        self,
        radius: f64,
        width: Option<f64>,
        height: Option<f64>,
        corner_radius: Option<f64>,
    ) -> Option<PlanOutline> {
        let w = width.filter(|w| *w > 0.0).unwrap_or(radius * 2.0);
        let h = height.filter(|h| *h > 0.0).unwrap_or(radius * 2.0);
        match self {
            CutShape::Circle | CutShape::Cylinder => None,
            CutShape::Square => Some(PlanOutline {
                width: radius * 2.0,
                height: radius * 2.0,
                corner_radius: 0.0,
            }),
            CutShape::Rectangle | CutShape::FilletedRectangle | CutShape::Stadium => {
                let r = if matches!(self, CutShape::Stadium) {
                    w.min(h) / 2.0
                } else {
                    0.0
                };
                Some(PlanOutline {
                    width: w,
                    height: h,
                    corner_radius: r,
                })
            }
            CutShape::RoundedSquare => {
                let short = w.min(h);
                let r = corner_radius.unwrap_or(0.2 * short);
                Some(PlanOutline {
                    width: w,
                    height: h,
                    corner_radius: r.clamp(0.0, short / 2.0),
                })
            }
        }
    }

    /// The footprint half-extents of a cut in the bin plane: the radius for a round shape,
    /// the rotated box of width × height otherwise.
    pub fn half_extents(
        self,
        radius: f64,
        width: Option<f64>,
        height: Option<f64>,
        rotation_deg: f64,
    ) -> (f64, f64) {
        // the box of the outline the cutter extrudes; a volume shape has none
        let Some(o) = self.plan_outline(radius, width, height, None) else {
            return (radius, radius);
        };
        let (w, h) = (o.width, o.height);
        let rot = rotation_deg.to_radians();
        let (c, s) = (rot.cos().abs(), rot.sin().abs());
        (w / 2.0 * c + h / 2.0 * s, w / 2.0 * s + h / 2.0 * c)
    }
}

/// A cut: the scoop that lets a finger lift a tool out of its pocket, or a bin-level channel
/// that joins several pockets. The same struct serves both.
///
/// `x` and `y` are millimetres in whatever frame its owner defines — the bin layout frame
/// (from the bin's top-left, y down) for a tool's finger hole and for a channel. `radius` is
/// the radius for the round shapes and half the side for squares; `width` and `height` apply
/// to the rectangular family (defaulting to `2 * radius`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    pub x: f64,
    pub y: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default)]
    pub shape: CutShape,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub corner_radius: Option<f64>,
    #[serde(default)]
    pub depth_override: Option<f64>,
    /// The tool this cut is pinned to: a channel pinned to a placed tool is carried by that
    /// tool's moves and turns; the tool is never moved by the channel.
    #[serde(default)]
    pub pinned_to: Option<i64>,
    /// Plane items sharing a number are selected and transformed together; cuts ignore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
}

fn default_radius() -> f64 {
    15.0
}

impl Cut {
    /// The plan outline this cut describes, if any.
    pub fn plan_outline(&self) -> Option<PlanOutline> {
        self.shape
            .plan_outline(self.radius, self.width, self.height, self.corner_radius)
    }

    /// The footprint half-extents of this cut in the bin plane.
    pub fn half_extents(&self) -> (f64, f64) {
        self.shape
            .half_extents(self.radius, self.width, self.height, self.rotation)
    }
}

/// The rim margin a ball dish keeps so it stays open at the surface, mm.
pub const SPHERE_RIM_MARGIN_MM: f64 = 0.5;

/// The depth a ball dish reaches: the resolved pocket depth, capped at the ball's diameter
/// less the rim margin (at exactly 2r the ball would be tangent to the surface, no opening).
pub fn sphere_dish_depth(radius: f64, pocket_depth: f64) -> f64 {
    pocket_depth.min(2.0 * radius - SPHERE_RIM_MARGIN_MM.min(radius))
}

/// The opening radius of a ball dish where it meets the top surface.
pub fn sphere_rim_radius(radius: f64, depth: f64) -> f64 {
    let drop = depth - radius;
    (radius * radius - drop * drop).max(0.0).sqrt()
}

/// How far a chord may sit from the true arc it approximates, mm. Every curve in the model is
/// tessellated to this tolerance, whatever its radius — no fixed segment count.
pub const CURVE_TOLERANCE_MM: f64 = 0.01;

/// The fewest segments a full circle may use, so a tiny radius still reads as round.
pub const MIN_CURVE_SEGMENTS: usize = 8;

/// The most segments a full circle may use, so a large radius cannot explode the mesh.
pub const MAX_CURVE_SEGMENTS: usize = 256;

/// The segments a full circle of `radius` needs to hold `tolerance`. A chord's sagitta is
/// `r * (1 - cos(pi / n))`, so `n = pi / acos(1 - tol / r)`.
pub fn arc_segments(radius: f64, tolerance: f64) -> usize {
    if radius <= tolerance || tolerance <= 0.0 {
        return MIN_CURVE_SEGMENTS;
    }
    let n = std::f64::consts::PI / (1.0 - tolerance / radius).acos();
    let n = if n.is_finite() {
        n.ceil() as usize
    } else {
        MIN_CURVE_SEGMENTS
    };
    n.clamp(MIN_CURVE_SEGMENTS, MAX_CURVE_SEGMENTS)
}

/// The segments one quarter-arc corner of a rounded rectangle needs, at least 2 so a corner
/// still reads as rounded.
pub fn corner_segments(radius: f64, tolerance: f64) -> usize {
    (arc_segments(radius, tolerance) as f64 / 4.0)
        .ceil()
        .max(2.0) as usize
}

#[cfg(test)]
mod cut_tests {
    use super::*;

    #[test]
    fn the_outline_family_is_one_rounded_rectangle() {
        use CutShape::*;
        // a circle and a drill have no plan outline of their own
        assert!(Circle.plan_outline(5.0, None, None, None).is_none());
        assert!(Cylinder.plan_outline(5.0, None, None, None).is_none());
        // a square is a rounded rectangle with a zero radius
        let sq = Square.plan_outline(4.0, None, None, None).unwrap();
        assert_eq!((sq.width, sq.height, sq.corner_radius), (8.0, 8.0, 0.0));
        // a rectangle carries its own width and height, no corner
        let rect = Rectangle
            .plan_outline(1.0, Some(12.0), Some(8.0), None)
            .unwrap();
        assert_eq!(
            (rect.width, rect.height, rect.corner_radius),
            (12.0, 8.0, 0.0)
        );
        // a stadium is the rounded rectangle with radius half the short side
        let st = Stadium
            .plan_outline(1.0, Some(24.0), Some(10.0), None)
            .unwrap();
        assert_eq!((st.width, st.height, st.corner_radius), (24.0, 10.0, 5.0));
        // a rounded square defaults to 20 % of the short side, clamped to half of it
        let rs = RoundedSquare
            .plan_outline(1.0, Some(12.0), Some(12.0), None)
            .unwrap();
        assert!((rs.corner_radius - 2.4).abs() < 1e-9);
        let capped = RoundedSquare
            .plan_outline(1.0, Some(12.0), Some(12.0), Some(99.0))
            .unwrap();
        assert_eq!(capped.corner_radius, 6.0);
        // a filleted rectangle is a plain rectangle in plan; its fillet is in depth
        assert!(FilletedRectangle.is_depth_filleted());
        let fr = FilletedRectangle
            .plan_outline(1.0, Some(12.0), Some(20.0), None)
            .unwrap();
        assert_eq!(fr.corner_radius, 0.0);
        // widths default to 2 * radius
        let d = Rectangle.plan_outline(3.0, None, None, None).unwrap();
        assert_eq!((d.width, d.height), (6.0, 6.0));
    }

    #[test]
    fn a_footprint_is_its_radius_or_its_rotated_box() {
        use CutShape::*;
        assert_eq!(Circle.half_extents(5.0, None, None, 0.0), (5.0, 5.0));
        assert_eq!(
            Cylinder.half_extents(3.0, Some(99.0), Some(99.0), 45.0),
            (3.0, 3.0)
        );
        assert_eq!(
            Stadium.half_extents(1.0, Some(24.0), Some(10.0), 0.0),
            (12.0, 5.0)
        );
        // a rotated box swaps its half-extents at a quarter turn
        let (hw, hh) = Rectangle.half_extents(1.0, Some(24.0), Some(10.0), 90.0);
        assert!((hw - 5.0).abs() < 1e-9 && (hh - 12.0).abs() < 1e-9);
        // a square is cut from its radius alone
        assert_eq!(
            Square.half_extents(5.0, Some(99.0), Some(99.0), 0.0),
            (5.0, 5.0)
        );
        // 45 degrees of a 10 x 10 square is 10 / sqrt(2) of half-extent each way
        let (hw, hh) = Square.half_extents(5.0, None, None, 45.0);
        assert!((hw - 5.0 * 2.0_f64.sqrt()).abs() < 1e-9 && (hw - hh).abs() < 1e-9);
    }

    #[test]
    fn the_tessellation_follows_a_tolerance_not_a_fixed_count() {
        // the tolerance is 0.01 mm of sagitta: a 2 mm radius needs few segments, a 25 mm
        // radius many, and both hold the same chord error
        assert!(arc_segments(2.0, 0.01) < arc_segments(10.0, 0.01));
        assert!(arc_segments(10.0, 0.01) < arc_segments(25.0, 0.01));
        for r in [0.5_f64, 2.0, 5.0, 10.0, 25.0] {
            let n = arc_segments(r, CURVE_TOLERANCE_MM) as f64;
            let sagitta = r * (1.0 - (std::f64::consts::PI / n).cos());
            assert!(
                sagitta <= CURVE_TOLERANCE_MM + 1e-12,
                "r={r}: {n} segments leaves a {sagitta} mm chord"
            );
        }
        // a tiny radius stays at the floor, a huge one at the ceiling
        assert_eq!(arc_segments(1e-6, 0.01), MIN_CURVE_SEGMENTS);
        assert_eq!(arc_segments(1e6, 0.000001), MAX_CURVE_SEGMENTS);
    }
}
