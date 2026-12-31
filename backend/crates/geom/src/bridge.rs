//! From a placed tool to a pocket: centre the outline in the bin, grow it by the fit
//! clearance, attach the depth override and re-express the thickness profile as fractions of
//! the outline's own extent. The rules (auto-size, centring, band maths) live in
//! `sporvaerk-core`; this module applies them to geometry.

use crate::spec::{DepthProfile, Pocket, ProfileStation};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::Vec2;
use sporvaerk_core::{Point, ThicknessStation, centre_shift, fraction_stations, placed_axis};

/// One placed tool's pocket inputs, in the tool's own frame (outline centred on the origin).
#[derive(Clone, Debug)]
pub struct ToolPocket<'a> {
    pub outline: &'a [Point],
    pub holes: &'a [Vec<Point>],
    /// Fit clearance: the outline grows by this, with a miter join (a rectangle grows to a
    /// rectangle).
    pub clearance: f64,
    /// The depth this placement asks for: its override, else the tool's measured thickness.
    pub depth_override: Option<f64>,
    /// The stored profile, if the tool has one.
    pub profile: Option<ToolProfile<'a>>,
    /// The tool's finger holes (the tool's own frame, mm).
    pub finger_holes: &'a [sporvaerk_core::Cut],
    /// Smooth the traced outline before the clearance is grown (the legacy default).
    pub smoothed: bool,
    /// Smoothing level in 0..1: the Douglas-Peucker tolerance is 0.3 + level * 1.2 mm.
    pub smooth_level: f64,
}

/// The stored thickness profile: axis in the tool frame, stations along it, depth step.
#[derive(Clone, Debug)]
pub struct ToolProfile<'a> {
    pub axis_deg: f64,
    pub step_mm: f64,
    pub stations: &'a [ThicknessStation],
    /// The placement's rotation: the profile axis turns with it.
    pub rotation_deg: f64,
}

/// Signed area of a closed ring (positive = counter-clockwise).
fn signed_area(ring: &[Vec2]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    sum / 2.0
}

/// Grow a ring set by `clearance` with a miter join, normalising winding first so the offset
/// has a region to grow. Returns None when the outline is empty or the offset empties it.
pub fn offset_rings(
    outer: &[Vec2],
    holes: &[Vec<Vec2>],
    clearance: f64,
) -> Option<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
    if outer.len() < 3 {
        return None;
    }
    if clearance <= 0.0 {
        return Some((outer.to_vec(), holes.to_vec()));
    }
    let mut rings: Vec<Vec<Vec2>> = Vec::new();
    rings.push(outer.to_vec());
    for h in holes {
        if h.len() >= 3 {
            rings.push(h.clone());
        }
    }
    for (i, ring) in rings.iter_mut().enumerate() {
        let want_ccw = i == 0;
        if (signed_area(ring) > 0.0) != want_ccw {
            ring.reverse();
        }
    }
    let cs = CrossSection::new(rings);
    if cs.area() <= 0.0 {
        return None;
    }
    // join_type 2 = Miter: an axis-aligned rectangle grows to a rectangle
    let grown = cs.offset_with_params(clearance, 2, 2.0, 0);
    if grown.area() <= 0.0 {
        return None;
    }
    let pieces = grown.decompose();
    let largest = if pieces.len() <= 1 {
        grown
    } else {
        pieces
            .into_iter()
            .max_by(|a, b| a.area().partial_cmp(&b.area()).unwrap())?
    };
    let polys = largest.to_polygons();
    if polys.is_empty() {
        return None;
    }
    let mut it = polys.into_iter();
    let out_outer = it.next()?;
    let out_holes: Vec<Vec<Vec2>> = it.filter(|h| h.len() >= 3).collect();
    Some((out_outer, out_holes))
}

/// Offset a ring set held as `Point`s (the foam sheet's caller) and return `Point`s.
pub fn offset_points_outline(
    outer: &[crate::smooth::Point],
    holes: &[Vec<crate::smooth::Point>],
    clearance: f64,
) -> Option<(Vec<crate::smooth::Point>, Vec<Vec<crate::smooth::Point>>)> {
    let o: Vec<Vec2> = outer.iter().map(|p| Vec2::new(p.x, p.y)).collect();
    let h: Vec<Vec<Vec2>> = holes
        .iter()
        .filter(|r| r.len() >= 3)
        .map(|r| r.iter().map(|p| Vec2::new(p.x, p.y)).collect())
        .collect();
    let (oo, oh) = offset_rings(&o, &h, clearance)?;
    let to_pt = |v: &Vec2| crate::smooth::Point { x: v.x, y: v.y };
    Some((
        oo.iter().map(to_pt).collect(),
        oh.iter().map(|r| r.iter().map(to_pt).collect()).collect(),
    ))
}

/// Centre a tool's outline in a `grid_x` × `grid_y` bin (layout frame, mm from the bin's
/// top-left), grow it by the clearance, and attach its depth and profile.
pub fn pocket_for_tool(tool: &ToolPocket, grid_x: f64, grid_y: f64) -> Option<Pocket> {
    if tool.outline.len() < 3 {
        return None;
    }
    // "smooth or simplify first, clearance last": vertex reduction erodes the outline by up
    // to its tolerance, and applied before the clearance that erosion can never eat into the
    // clearance — the printed pocket is the previewed shape grown by the clearance.
    let prepared = crate::smooth::prepare_outline(tool.outline, tool.smoothed, tool.smooth_level);
    if prepared.len() < 3 {
        return None;
    }
    let (dx, dy) = centre_shift(&prepared, grid_x, grid_y);
    let laid_out: Vec<Vec2> = prepared
        .iter()
        .map(|p| Vec2::new(p.x + dx, p.y + dy))
        .collect();
    let laid_out_holes: Vec<Vec<Vec2>> = tool
        .holes
        .iter()
        .filter(|ring| ring.len() >= 3)
        .map(|ring| ring.iter().map(|p| Vec2::new(p.x + dx, p.y + dy)).collect())
        .collect();

    let (outer, holes) = offset_rings(&laid_out, &laid_out_holes, tool.clearance)?;

    let profile = tool.profile.as_ref().and_then(|prof| {
        if prof.stations.is_empty() {
            return None;
        }
        // the legacy generation_profile re-expresses stations against the library outline,
        // so a fraction stays where the photo put it even after smoothing
        let stations = fraction_stations(prof.axis_deg, prof.stations, tool.outline);
        let t_max = prof
            .stations
            .iter()
            .map(|s| s.thickness_mm)
            .fold(0.0_f64, f64::max);
        Some(DepthProfile {
            axis_deg: placed_axis(prof.axis_deg, prof.rotation_deg),
            t_max,
            step_mm: prof.step_mm,
            stations: stations
                .into_iter()
                .map(|s| ProfileStation {
                    f: s.f,
                    thickness_mm: s.thickness_mm,
                })
                .collect(),
            cross: Vec::new(),
            length: Vec::new(),
            width: Vec::new(),
            fillet: 0.0,
        })
    });

    // the finger holes live in the tool's own frame; the pocket outline was shifted by the
    // same centre shift, so the holes shift with it
    let finger_holes: Vec<sporvaerk_core::Cut> = tool
        .finger_holes
        .iter()
        .map(|h| {
            let mut shifted = h.clone();
            shifted.x += dx;
            shifted.y += dy;
            shifted
        })
        .collect();
    Some(Pocket {
        points: outer
            .into_iter()
            .map(|v| Point { x: v.x, y: v.y })
            .collect(),
        holes: holes
            .into_iter()
            .map(|ring| ring.into_iter().map(|v| Point { x: v.x, y: v.y }).collect())
            .collect(),
        depth_override: tool.depth_override,
        profile,
        finger_holes,
    })
}

/// Rotate a point about the mean of a ring (the tool frame's own centre), degrees CCW.
fn rotate_about_mean(points: &[Point], mean: (f64, f64), angle_deg: f64) -> Vec<Vec2> {
    let rad = angle_deg.to_radians();
    let (s, c) = (rad.sin(), rad.cos());
    points
        .iter()
        .map(|p| {
            let dx = p.x - mean.0;
            let dy = p.y - mean.1;
            Vec2::new(mean.0 + dx * c - dy * s, mean.1 + dx * s + dy * c)
        })
        .collect()
}

fn ring_mean(points: &[Point]) -> (f64, f64) {
    let n = points.len() as f64;
    let x = points.iter().map(|p| p.x).sum::<f64>() / n;
    let y = points.iter().map(|p| p.y).sum::<f64>() / n;
    (x, y)
}

/// Place a tool's pocket at a caller-named centre and quarter turn in the bin's layout frame
/// (millimetres from the bin's top-left, y down): the outline is prepared as its row asks,
/// rotated about its own centre, grown by the fit clearance, and translated so the grown
/// pocket's bounding-box centre lands on `centre`. The inset and the grid stay the auto-size
/// rule's: this only answers where the pocket sits.
pub fn placed_pocket(tool: &ToolPocket, centre: (f64, f64), rotation_deg: f64) -> Option<Pocket> {
    if tool.outline.len() < 3 {
        return None;
    }
    let prepared = crate::smooth::prepare_outline(tool.outline, tool.smoothed, tool.smooth_level);
    if prepared.len() < 3 {
        return None;
    }
    let mean = ring_mean(&prepared);
    let ring = rotate_about_mean(&prepared, mean, rotation_deg);
    let hole_rings: Vec<Vec<Vec2>> = tool
        .holes
        .iter()
        .filter(|h| h.len() >= 3)
        .map(|h| rotate_about_mean(h, mean, rotation_deg))
        .collect();

    let (outer, holes) = offset_rings(&ring, &hole_rings, tool.clearance)?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for p in &outer {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    // the grown pocket's bounding-box centre to the named centre
    let dx = centre.0 - (min_x + max_x) / 2.0;
    let dy = centre.1 - (min_y + max_y) / 2.0;

    let profile = tool.profile.as_ref().and_then(|prof| {
        if prof.stations.is_empty() {
            return None;
        }
        let stations = fraction_stations(prof.axis_deg, prof.stations, tool.outline);
        let t_max = prof
            .stations
            .iter()
            .map(|s| s.thickness_mm)
            .fold(0.0_f64, f64::max);
        Some(DepthProfile {
            axis_deg: placed_axis(prof.axis_deg, rotation_deg),
            t_max,
            step_mm: prof.step_mm,
            stations: stations
                .into_iter()
                .map(|s| ProfileStation {
                    f: s.f,
                    thickness_mm: s.thickness_mm,
                })
                .collect(),
            cross: Vec::new(),
            length: Vec::new(),
            width: Vec::new(),
            fillet: 0.0,
        })
    });

    let finger_holes: Vec<sporvaerk_core::Cut> = tool
        .finger_holes
        .iter()
        .map(|h| {
            let rad = rotation_deg.to_radians();
            let (s, c) = (rad.sin(), rad.cos());
            let hx = h.x - mean.0;
            let hy = h.y - mean.1;
            let mut shifted = h.clone();
            shifted.x = mean.0 + hx * c - hy * s + dx;
            shifted.y = mean.1 + hx * s + hy * c + dy;
            shifted.rotation = h.rotation + rotation_deg;
            shifted
        })
        .collect();

    Some(Pocket {
        points: outer
            .into_iter()
            .map(|v| Point {
                x: v.x + dx,
                y: v.y + dy,
            })
            .collect(),
        holes: holes
            .into_iter()
            .map(|ring| {
                ring.into_iter()
                    .map(|v| Point {
                        x: v.x + dx,
                        y: v.y + dy,
                    })
                    .collect()
            })
            .collect(),
        depth_override: tool.depth_override,
        profile,
        finger_holes,
    })
}
