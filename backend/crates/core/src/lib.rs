//! Domain types and the pure rules the rest of the backend is built from.
//!
//! Nothing here does I/O or knows about HTTP, sqlite or a file format. It holds the rules that
//! must have exactly one implementation: the pocket depth, its floor and its clamps.

pub mod cut;
pub mod plumb;
pub mod smooth;
pub mod symmetry;

pub use cut::{
    CURVE_TOLERANCE_MM, Cut, CutShape, MAX_CURVE_SEGMENTS, MIN_CURVE_SEGMENTS, PlanOutline,
    SPHERE_RIM_MARGIN_MM, arc_segments, corner_segments, sphere_dish_depth, sphere_rim_radius,
};

use serde::{Deserialize, Serialize};

/// A point in millimetres, in whatever frame its owner defines.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// One measured station of a tool's thickness profile: the thickness at `u` mm along the
/// profile axis, in the tool's own frame.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThicknessStation {
    pub u: f64,
    pub thickness_mm: f64,
}

/// The pocket depth rule: the thickest station sits flush with the top face, so the floor
/// sits at its radius there and rises under the thinner stations.
///
/// `depth(u) = (t_max + t(u)) / 2`, never deeper than the tool is thick.
pub fn depth_at(thickness_mm: f64, t_max: f64) -> f64 {
    (t_max + thickness_mm.min(t_max)) / 2.0
}

/// Round a pocket depth up to the next multiple of `step` (0.1 mm for a printer, 1-2 mm for a
/// foam knife's passes). A step of zero leaves the value unchanged.
pub fn quantise_depth_up(value: f64, step: f64) -> f64 {
    if step <= 0.0 {
        return value;
    }
    (value / step).ceil() * step
}

/// The pocket depth for one station of a profile at a step.
pub fn station_depth(station: &ThicknessStation, t_max: f64, step: f64) -> f64 {
    quantise_depth_up(depth_at(station.thickness_mm, t_max), step)
}

/// The shallowest pocket that is cut, mm.
pub const MIN_POCKET_DEPTH_MM: f64 = 5.0;

/// The pocket depth clamp: `min(max_depth, max(5, value))`.
pub fn clamp_pocket_depth(value: f64, max_depth: f64) -> f64 {
    max_depth.min(MIN_POCKET_DEPTH_MM.max(value))
}

/// The depth a placed tool inherits with no override: its measured thickness, else the bin's
/// cutout depth, clamped like the generator.
pub fn resolve_pocket_depth(
    depth_override: Option<f64>,
    thickness_mm: Option<f64>,
    cutout_depth: f64,
    max_depth: f64,
) -> f64 {
    let base = depth_override.or(thickness_mm).unwrap_or(cutout_depth);
    clamp_pocket_depth(base, max_depth)
}

/// The default depth step: 0.1 mm for a printer; raise it to the foam knife's pass.
pub const DEPTH_BAND_STEP_MM: f64 = 0.1;

/// Stations thinner than this measured nothing: they carry no band.
pub const MIN_STATION_THICKNESS_MM: f64 = 0.1;

/// One point of a hand-tuned section: where it sits (0 to 1), how far the floor rises there,
/// and whether the curve turns sharply at it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Knot {
    pub at: f64,
    pub rise: f64,
    #[serde(default)]
    pub sharp: bool,
}

/// One cuttable depth band: between `u0` and `u1` along the profile axis the pocket is cut
/// to `depth_mm`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub u0: f64,
    pub u1: f64,
    pub depth_mm: f64,
}

/// The pocket depth every station asks for, as bands between neighbouring stations.
///
/// `depth(u) = (t_max + t(u)) / 2` rounded up to `step`; the band edges are the midpoints
/// between stations, and the first and last band are open by half a station gap so the
/// outline is covered whole. Adjacent bands of equal depth merge into one level. No depth
/// exceeds `t_max`.
pub fn depth_bands(stations: &[ThicknessStation], t_max: f64, step: f64) -> Vec<Band> {
    if stations.is_empty() {
        return Vec::new();
    }
    let values: Vec<f64> = stations.iter().map(|s| s.thickness_mm.min(t_max)).collect();
    let us: Vec<f64> = stations.iter().map(|s| s.u).collect();
    let (first_gap, last_gap) = if us.len() > 1 {
        (us[1] - us[0], us[us.len() - 1] - us[us.len() - 2])
    } else {
        (1.0, 1.0)
    };
    let mut edges = vec![us[0] - first_gap / 2.0];
    for i in 0..us.len().saturating_sub(1) {
        edges.push((us[i] + us[i + 1]) / 2.0);
    }
    edges.push(us[us.len() - 1] + last_gap / 2.0);

    let mut bands: Vec<Band> = Vec::new();
    for (i, v) in values.iter().enumerate() {
        let depth = quantise_depth_up((t_max + v) / 2.0, step);
        let (u0, u1) = (edges[i], edges[i + 1]);
        if let Some(last) = bands.last_mut()
            && (last.depth_mm - depth).abs() < 1e-9
        {
            last.u1 = u1;
            continue;
        }
        bands.push(Band {
            u0,
            u1,
            depth_mm: depth,
        });
    }
    bands
}

/// Merge adjacent bands that ended up at the same depth (after clamping).
pub fn merge_bands(bands: &[Band]) -> Vec<Band> {
    let mut merged: Vec<Band> = Vec::new();
    for b in bands {
        if let Some(last) = merged.last_mut()
            && (last.depth_mm - b.depth_mm).abs() < 1e-9
        {
            last.u1 = b.u1;
            continue;
        }
        merged.push(*b);
    }
    merged
}

/// Cap every band at the pocket ceiling, keeping the 5 mm floor: the flat pocket's own rules.
pub fn cap_bands(bands: &[Band], ceiling: f64, step: f64) -> Vec<Band> {
    merge_bands(
        &bands
            .iter()
            .map(|b| Band {
                u0: b.u0,
                u1: b.u1,
                depth_mm: ceiling.min(5.0_f64.max(quantise_depth_up(b.depth_mm, step))),
            })
            .collect::<Vec<_>>(),
    )
}

/// The Gridfinity grid pitch, mm. The single source for every size rule in this crate.
pub const GRID_MM: f64 = 42.0;
/// Extra clearance the auto-sizer keeps beyond the pockets' own margins, mm.
pub const AUTOSIZE_MARGIN_MM: f64 = 0.5;
/// The stacking lip's inward reach from the bin wall, mm (LIP_D0 + LIP_D2): the wall/lip
/// space every pocket clip and the auto-sizer reserve.
pub const LIP_INSET_MM: f64 = 2.6;

/// The interior inset a bin reserves: the wall thickness, or the lip's reach when it has one.
pub fn bin_interior_inset(wall_thickness: f64, stacking_lip: bool) -> f64 {
    wall_thickness.max(if stacking_lip { LIP_INSET_MM } else { 0.0 })
}

/// The default outer margin: the distance a bin keeps clear between its edge and anything cut
/// into it, millimetres.
pub const DEFAULT_MARGIN_MM: f64 = 5.0;

/// The inset every cut keeps: the structural wall/lip rule, or the caller's outer margin when
/// that is larger. Nothing is cut closer to the bin's edge than this.
pub fn interior_inset(wall_thickness: f64, stacking_lip: bool, margin_mm: f64) -> f64 {
    bin_interior_inset(wall_thickness, stacking_lip).max(margin_mm)
}

/// Largest grid a bin may have, in units per axis, and in cells in total.
pub const MAX_BIN_GRID_UNITS: f64 = 25.0;
pub const MAX_BIN_GRID_CELLS: i64 = 100;

/// The grid a group of pockets needs: whole cells only, never below 1×1, always with the
/// 0.5 mm auto-size margin.
pub fn auto_size(span_w: f64, span_h: f64, inset: f64, padding: f64) -> (f64, f64) {
    let need_w = span_w + 2.0 * inset + 2.0 * padding + AUTOSIZE_MARGIN_MM;
    let need_h = span_h + 2.0 * inset + 2.0 * padding + AUTOSIZE_MARGIN_MM;
    let gx = 1.0_f64.max((need_w / GRID_MM).ceil());
    let gy = 1.0_f64.max((need_h / GRID_MM).ceil());
    (gx, gy)
}

/// Whether a grid is a whole number of cells and fits inside the largest bin the generator
/// accepts: each axis at least 1 and an integer, at most 25 units per axis and 100 cells.
pub fn grid_fits(grid_x: f64, grid_y: f64) -> bool {
    grid_x.fract() == 0.0
        && grid_y.fract() == 0.0
        && grid_x >= 1.0
        && grid_y >= 1.0
        && grid_x <= MAX_BIN_GRID_UNITS
        && grid_y <= MAX_BIN_GRID_UNITS
        && (grid_x as i64) * (grid_y as i64) <= MAX_BIN_GRID_CELLS
}

/// The (min, max) of the points' projection on an axis, degrees CCW from +x.
pub fn extent_along(points: &[Point], axis_deg: f64) -> (f64, f64) {
    let a = axis_deg.to_radians();
    let (c, s) = (a.cos(), a.sin());
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for p in points {
        let u = p.x * c + p.y * s;
        lo = lo.min(u);
        hi = hi.max(u);
    }
    (lo, hi)
}

/// A station of a depth profile in the generator's frame: `f` is the fraction of the outline's
/// extent along the axis (0 at the start, 1 at the end), `thickness_mm` the thickness there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileFraction {
    pub f: f64,
    pub thickness_mm: f64,
}

/// The stored profile re-expressed for the generator: each station as a fraction of the
/// outline's own extent along the stored axis — a fraction survives smoothing, clearance and
/// the bin offset. The axis itself is turned separately by `placed_axis`.
pub fn fraction_stations(
    axis_deg: f64,
    stations: &[ThicknessStation],
    outline: &[Point],
) -> Vec<ProfileFraction> {
    if outline.is_empty() || stations.is_empty() {
        return Vec::new();
    }
    let (lo, hi) = extent_along(outline, axis_deg);
    let span = hi - lo;
    let mut out: Vec<ProfileFraction> = stations
        .iter()
        .map(|st| {
            let f = if span > 1e-9 { (st.u - lo) / span } else { 0.5 };
            ProfileFraction {
                f: f.clamp(0.0, 1.0),
                thickness_mm: st.thickness_mm,
            }
        })
        .collect();
    out.sort_by(|a, b| a.f.partial_cmp(&b.f).unwrap());
    out
}

/// The axis of the generator profile: the stored axis turned by the placement rotation.
pub fn placed_axis(stored_axis_deg: f64, rotation_deg: f64) -> f64 {
    stored_axis_deg + rotation_deg
}

/// The depth a placement asks for: its own override, else the tool's measured thickness.
pub fn effective_depth_override(
    depth_override: Option<f64>,
    thickness_mm: Option<f64>,
) -> Option<f64> {
    depth_override.or(thickness_mm)
}

/// Shift that puts a group's bounding-box centre at the bin's centre (layout frame, mm from
/// the bin's top-left corner). Returns (dx, dy) to add to every point.
pub fn centre_shift(points: &[Point], grid_x: f64, grid_y: f64) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for p in points {
        min_x = min_x.min(p.x);
        max_x = max_x.max(p.x);
        min_y = min_y.min(p.y);
        max_y = max_y.max(p.y);
    }
    let bin_w = grid_x * GRID_MM;
    let bin_h = grid_y * GRID_MM;
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    (bin_w / 2.0 - cx, bin_h / 2.0 - cy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_depth_rule_is_half_the_max_plus_the_station() {
        // A 33 mm handle and a 13 mm bit holder: the handle sits flush at 33 mm, the bit
        // holder gets a 23 mm floor.
        assert_eq!(depth_at(33.0, 33.0), 33.0);
        assert_eq!(depth_at(13.0, 33.0), 23.0);
    }

    #[test]
    fn the_depth_rule_never_claims_a_tool_thicker_than_it_is() {
        assert_eq!(depth_at(40.0, 33.0), 33.0);
    }

    #[test]
    fn the_outer_margin_raises_the_interior_inset() {
        // the wall/lip rule is the floor
        assert_eq!(interior_inset(1.6, true, 0.0), 2.6);
        assert_eq!(interior_inset(1.6, false, 0.0), 1.6);
        // the default margin is the inset when the bin carries one
        assert_eq!(interior_inset(1.6, true, DEFAULT_MARGIN_MM), 5.0);
        assert_eq!(interior_inset(1.6, false, DEFAULT_MARGIN_MM), 5.0);
        // a margin above the rule wins; a margin below it keeps the rule
        assert_eq!(interior_inset(1.6, false, 8.0), 8.0);
        assert_eq!(interior_inset(1.6, true, 1.0), 2.6);
    }

    #[test]
    fn depths_round_up_to_the_step() {
        assert_eq!(quantise_depth_up(23.0, 0.1), 23.0);
        assert_eq!(quantise_depth_up(23.0, 2.0), 24.0);
        assert_eq!(quantise_depth_up(16.5, 2.0), 18.0);
        assert_eq!(quantise_depth_up(16.5, 0.0), 16.5);
    }

    #[test]
    fn the_step_is_the_knob_for_foam_and_printing() {
        let handle = ThicknessStation {
            u: 0.0,
            thickness_mm: 33.0,
        };
        let chuck = ThicknessStation {
            u: 100.0,
            thickness_mm: 13.0,
        };
        assert_eq!(station_depth(&handle, 33.0, 0.1), 33.0);
        assert_eq!(station_depth(&chuck, 33.0, 0.1), 23.0);
        assert_eq!(station_depth(&handle, 33.0, 2.0), 34.0);
        assert_eq!(station_depth(&chuck, 33.0, 2.0), 24.0);
    }

    #[test]
    fn the_pocket_floor_is_five_millimetres_and_the_bin_maximum_clamps() {
        assert_eq!(clamp_pocket_depth(2.0, 21.0), 5.0);
        assert_eq!(clamp_pocket_depth(30.0, 21.0), 21.0);
        assert_eq!(clamp_pocket_depth(12.0, 21.0), 12.0);
    }

    #[test]
    fn an_override_wins_over_the_measured_thickness_and_the_bin_default() {
        assert_eq!(
            resolve_pocket_depth(Some(12.0), Some(9.5), 20.0, 21.0),
            12.0
        );
        assert_eq!(resolve_pocket_depth(None, Some(9.5), 20.0, 21.0), 9.5);
        assert_eq!(resolve_pocket_depth(None, None, 20.0, 21.0), 20.0);
    }

    #[test]
    fn a_profile_becomes_bands_between_the_station_midpoints() {
        // 0 mm: 33 thick, 50 mm: 13 thick, 100 mm: 13 thick, step 2 mm.
        let stations = vec![
            ThicknessStation {
                u: 0.0,
                thickness_mm: 33.0,
            },
            ThicknessStation {
                u: 50.0,
                thickness_mm: 13.0,
            },
            ThicknessStation {
                u: 100.0,
                thickness_mm: 13.0,
            },
        ];
        let bands = depth_bands(&stations, 33.0, 2.0);
        // (33+33)/2 = 33 -> 34; (33+13)/2 = 23 -> 24; the last two stations merge.
        assert_eq!(bands.len(), 2);
        assert_eq!(bands[0].depth_mm, 34.0);
        assert_eq!(bands[0].u0, -25.0);
        assert_eq!(bands[0].u1, 25.0);
        assert_eq!(bands[1].depth_mm, 24.0);
        assert_eq!(bands[1].u1, 125.0);
    }

    #[test]
    fn one_station_is_one_band_a_millimetre_wide() {
        let stations = vec![ThicknessStation {
            u: 10.0,
            thickness_mm: 20.0,
        }];
        let bands = depth_bands(&stations, 20.0, 0.1);
        assert_eq!(bands.len(), 1);
        assert_eq!(bands[0].depth_mm, 20.0);
        assert_eq!((bands[0].u0, bands[0].u1), (9.5, 10.5));
    }

    #[test]
    fn bands_never_exceed_t_max_and_merge_when_equal() {
        let stations = vec![
            ThicknessStation {
                u: 0.0,
                thickness_mm: 40.0,
            },
            ThicknessStation {
                u: 10.0,
                thickness_mm: 20.0,
            },
        ];
        let bands = depth_bands(&stations, 20.0, 0.1);
        // both clamp to t_max: one band at 20 mm, never deeper
        assert_eq!(bands.len(), 1);
        assert_eq!(bands[0].depth_mm, 20.0);
    }

    #[test]
    fn an_override_caps_every_band_and_a_shallow_band_keeps_the_five_millimetre_floor() {
        let stations = vec![
            ThicknessStation {
                u: 0.0,
                thickness_mm: 33.0,
            },
            ThicknessStation {
                u: 50.0,
                thickness_mm: 13.0,
            },
        ];
        let bands = depth_bands(&stations, 33.0, 0.1);
        let capped = cap_bands(&bands, 12.0, 0.1);
        assert!(capped.iter().all(|b| b.depth_mm <= 12.0));
        // the ceiling is the physical maximum: it wins even below the 5 mm floor, and
        // equal capped bands merge into one level
        let capped_low = cap_bands(&bands, 3.0, 0.1);
        assert!(capped_low.iter().all(|b| b.depth_mm == 3.0));
        assert_eq!(capped_low.len(), 1);
        // a generous ceiling leaves the 5 mm floor in charge of a shallow band
        let shallow = depth_bands(
            &[ThicknessStation {
                u: 0.0,
                thickness_mm: 1.0,
            }],
            1.0,
            0.1,
        );
        let floored = cap_bands(&shallow, 100.0, 0.1);
        assert_eq!(floored.len(), 1);
        assert_eq!(floored[0].depth_mm, 5.0);
    }

    #[test]
    fn auto_size_wraps_the_span_in_whole_cells_with_the_margin() {
        // a 42 mm pocket with 1.6 mm inset: 42 + 3.2 + 0.5 = 45.7 -> 2 cells wide, 1 tall
        let (gx, gy) = auto_size(42.0, 22.0, 1.6, 0.0);
        assert_eq!((gx, gy), (2.0, 1.0));
        // a 40 mm pocket fits one cell: 40 + 3.2 + 0.5 = 43.7 -> 2? no: 43.7/42 = 1.04 -> 2
        let (gx, gy) = auto_size(40.0, 20.0, 1.6, 0.0);
        assert_eq!((gx, gy), (2.0, 1.0));
        // 35 mm: 35 + 3.2 + 0.5 = 38.7 -> 1 cell
        let (gx, gy) = auto_size(35.0, 20.0, 1.6, 0.0);
        assert_eq!((gx, gy), (1.0, 1.0));
    }

    #[test]
    fn the_grid_fits_rule_matches_the_legacy_limits() {
        assert!(grid_fits(2.0, 1.0));
        assert!(grid_fits(10.0, 10.0));
        assert!(!grid_fits(25.5, 1.0));
        assert!(!grid_fits(11.0, 10.0), "121 cells exceeds 100");
        assert!(!grid_fits(2.5, 1.0), "a fractional grid does not fit");
    }

    #[test]
    fn a_profile_becomes_fractions_of_the_outline_extent() {
        // a 40 mm long outline from x = -20 to 20, profile along x
        let outline = vec![
            Point { x: -20.0, y: -10.0 },
            Point { x: 20.0, y: -10.0 },
            Point { x: 20.0, y: 10.0 },
            Point { x: -20.0, y: 10.0 },
        ];
        let stations = vec![
            ThicknessStation {
                u: -20.0,
                thickness_mm: 20.0,
            },
            ThicknessStation {
                u: 20.0,
                thickness_mm: 8.0,
            },
        ];
        let fr = fraction_stations(0.0, &stations, &outline);
        assert_eq!(fr.len(), 2);
        assert_eq!(
            fr[0],
            ProfileFraction {
                f: 0.0,
                thickness_mm: 20.0
            }
        );
        assert_eq!(
            fr[1],
            ProfileFraction {
                f: 1.0,
                thickness_mm: 8.0
            }
        );
        // a station outside the outline clamps to the ends
        let outside = vec![ThicknessStation {
            u: 60.0,
            thickness_mm: 5.0,
        }];
        assert_eq!(fraction_stations(0.0, &outside, &outline)[0].f, 1.0);
        // a 90-degree rotation turns the axis, not the fractions
        assert_eq!(placed_axis(0.0, 90.0), 90.0);
    }

    #[test]
    fn the_group_is_centred_in_the_bin() {
        // outline centred at (0, 0) in its own frame -> shifted to the 84 x 42 bin centre
        let pts = vec![Point { x: -20.0, y: -10.0 }, Point { x: 20.0, y: 10.0 }];
        let (dx, dy) = centre_shift(&pts, 2.0, 1.0);
        assert_eq!((dx, dy), (42.0, 21.0));
        // a group already off-centre is moved by the same rule
        let pts = vec![Point { x: 10.0, y: 5.0 }, Point { x: 30.0, y: 15.0 }];
        let (dx, dy) = centre_shift(&pts, 2.0, 1.0);
        assert_eq!((dx, dy), (22.0, 11.0));
    }

    #[test]
    fn a_placement_asks_for_its_override_else_the_tool_thickness() {
        assert_eq!(effective_depth_override(Some(12.0), Some(9.5)), Some(12.0));
        assert_eq!(effective_depth_override(None, Some(9.5)), Some(9.5));
        assert_eq!(effective_depth_override(None, None), None);
    }
}

/// The smallest centre a channel's footprint allows inside the bin's wall keep-out, and the
/// largest: `(lo_x, hi_x, lo_y, hi_y)` in bin-layout millimetres. A channel larger than the
/// keep-out gets `lo > hi`, which `clamp_channel_to_wall` centres.
pub fn channel_centre_bounds(
    half_w: f64,
    half_h: f64,
    grid_x: f64,
    grid_y: f64,
    margin: f64,
) -> (f64, f64, f64, f64) {
    let width = grid_x * GRID_MM;
    let height = grid_y * GRID_MM;
    (
        margin + half_w,
        width - margin - half_w,
        margin + half_h,
        height - margin - half_h,
    )
}

/// Clamp a channel's centre to its bounds: the editor's drag rule. A channel whose footprint
/// is larger than the keep-out is centred instead.
pub fn clamp_channel_centre(x: f64, lo: f64, hi: f64) -> f64 {
    if lo > hi {
        (lo + hi) / 2.0
    } else {
        x.clamp(lo, hi)
    }
}

#[cfg(test)]
mod channel_tests {
    use super::*;

    #[test]
    fn a_channel_centre_is_clamped_into_the_wall_keep_out() {
        // a 2x1 bin, 5 mm half-extent, margin 1.6 + 1 + 0 = 2.6
        let (lo_x, hi_x, lo_y, hi_y) = channel_centre_bounds(5.0, 5.0, 2.0, 1.0, 2.6);
        assert_eq!((lo_x, hi_x), (7.6, 84.0 - 7.6));
        assert_eq!((lo_y, hi_y), (7.6, 42.0 - 7.6));
        // a channel dragged into the wall is pulled back to the keep-out
        assert_eq!(clamp_channel_centre(2.0, lo_x, hi_x), 7.6);
        assert_eq!(clamp_channel_centre(100.0, lo_x, hi_x), 76.4);
        // one already inside is untouched
        assert_eq!(clamp_channel_centre(42.0, lo_x, hi_x), 42.0);
        // a channel larger than the keep-out is centred, not pushed out
        let (lo_x, hi_x, _, _) = channel_centre_bounds(50.0, 5.0, 2.0, 1.0, 2.6);
        assert!(lo_x > hi_x);
        assert!((clamp_channel_centre(10.0, lo_x, hi_x) - 42.0).abs() < 1e-9);
    }
}
