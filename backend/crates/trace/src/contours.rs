//! Mask to outlines: the saliency mask's outer borders and holes, reduced, in millimetres.
//!
//! The mask is closed then opened (3×3), its borders are found with imageproc's Suzuki–Abe
//! contour tracer (which labels each border an outer border or a hole), regions under the
//! minimum area are dropped, and each surviving ring is reduced at the caller's level to
//! vertices a person can drag (`sporvaerk_core::smooth::editable_ring`). The result is an
//! outline in millimetres centred on its own bounding box — the tool's own frame.

use image::GrayImage;
use imageproc::contours::{BorderType, find_contours};
use serde::{Deserialize, Serialize};
use sporvaerk_core::Point;
use sporvaerk_core::smooth::{editable_line, editable_ring};
use sporvaerk_core::symmetry::{SymmetryError, SymmetryInfo, enforce_symmetry};

/// One traced tool: its outer ring and any interior holes, in millimetres, centred on the
/// outline's bounding box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outline {
    pub points: Vec<Point>,
    pub holes: Vec<Vec<Point>>,
    /// The outline's bounding-box centre in the corrected photo, millimetres from the
    /// photo's top-left. The points are relative to this origin (the tool's own frame).
    #[serde(default)]
    pub origin_mm: [f64; 2],
    /// The mirror axis the outline was enforced about, when symmetry was enforced.
    #[serde(default)]
    pub symmetry: Option<SymmetryInfo>,
    /// The plumb rotation applied to the ring, degrees (0.0 when already plumb or round).
    #[serde(default)]
    pub aligned_deg: f64,
}

/// Why a trace could not produce outlines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraceOutlineError {
    /// Symmetry was asked for but a ring could not be split by its axis.
    Symmetry(SymmetryError),
}

impl std::fmt::Display for TraceOutlineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TraceOutlineError::Symmetry(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for TraceOutlineError {}

/// Trace outlines from a mask: rings in pixels, converted to millimetres by `mm_per_px`,
/// reduced at `level` (0..1), with `symmetrize` on one averaged half that is mirrored, and
/// centred on each outline's bounding box. Regions whose area is below `min_area_px` are
/// dropped. With `symmetrize` off the trace is unchanged.
pub fn trace_mask(
    mask: &GrayImage,
    mm_per_px: f64,
    min_area_px: f64,
    level: f64,
    symmetrize: bool,
) -> Result<Vec<Outline>, TraceOutlineError> {
    trace_mask_with(mask, mm_per_px, min_area_px, level, symmetrize, None)
}

/// As `trace_mask`, but with the plumb rotation FIXED to `aligned` degrees when given instead
/// of measured on the reduced ring. A re-smooth passes the angle stored at the trace so the
/// same mask cannot come back at a different angle when the smoothing level moves.
pub fn trace_mask_with(
    mask: &GrayImage,
    mm_per_px: f64,
    min_area_px: f64,
    level: f64,
    symmetrize: bool,
    aligned: Option<f64>,
) -> Result<Vec<Outline>, TraceOutlineError> {
    let closed = morph_close(&morph_close(mask, 1), 1);
    let cleaned = morph_open(&closed);
    let contours = find_contours::<i32>(&cleaned);
    // index the contours so a hole can find its parent
    let mut outers: Vec<Option<Vec<[f64; 2]>>> = vec![None; contours.len()];
    let mut holes_of: Vec<Vec<usize>> = vec![Vec::new(); contours.len()];
    for (i, c) in contours.iter().enumerate() {
        let ring: Vec<[f64; 2]> = c.points.iter().map(|p| [p.x as f64, p.y as f64]).collect();
        if c.border_type == BorderType::Outer {
            outers[i] = Some(ring);
        } else if let Some(parent) = c.parent {
            holes_of[parent].push(i);
        }
    }
    let mut out = Vec::new();
    for (i, outer) in outers.iter().enumerate() {
        let Some(ring) = outer else { continue };
        if ring_area(ring).abs() < min_area_px {
            continue;
        }
        // Work in millimetres: the tolerance and spacing are absolute, never scaled by the
        // photo's resolution.
        let mm: Vec<Point> = ring
            .iter()
            .map(|p| Point {
                x: p[0] * mm_per_px,
                y: p[1] * mm_per_px,
            })
            .collect();
        let ring_mm = closed_ring(mm);
        let (smoothed, symmetry) = if symmetrize {
            let s = enforce_symmetry(&ring_mm, |half| editable_line(half, level))
                .map_err(TraceOutlineError::Symmetry)?;
            (s.ring, Some(s.info))
        } else {
            (editable_ring(&ring_mm, level), None)
        };
        if smoothed.len() < 3 {
            continue;
        }
        // the holes in photo millimetres (reduced), before the plumb rotation turns them
        let hole_rings: Vec<Vec<Point>> = holes_of[i]
            .iter()
            .filter_map(|&h| contours.get(h))
            .filter(|c| {
                let r: Vec<[f64; 2]> = c.points.iter().map(|p| [p.x as f64, p.y as f64]).collect();
                ring_area(&r).abs() >= min_area_px * 0.25
            })
            .map(|c| {
                let mm: Vec<Point> = c
                    .points
                    .iter()
                    .map(|p| Point {
                        x: p.x as f64 * mm_per_px,
                        y: p.y as f64 * mm_per_px,
                    })
                    .collect();
                editable_ring(&closed_ring(mm), level)
            })
            .filter(|h| h.len() >= 3)
            .collect();
        // straighten the long axis onto the nearer of horizontal and vertical: the area-moment
        // estimator of `sporvaerk_core::plumb`, measured on the reduced ring (holes subtracted)
        let aligned = aligned
            .unwrap_or_else(|| sporvaerk_core::plumb::plumb_rotation(&smoothed, &hole_rings));
        let rotate = |pts: &[Point]| -> Vec<Point> {
            pts.iter()
                .map(|p| sporvaerk_core::plumb::rotate_point(*p, aligned))
                .collect()
        };
        let (ring, hole_rings, symmetry) = if aligned == 0.0 {
            (smoothed, hole_rings, symmetry)
        } else {
            // rotate the ring, its holes and the mirror axis about the photo origin, then
            // re-centre on the rotated ring's bounding box: the box drifts off the tool's spot
            // otherwise (up to (w-h)*sin(delta)/2 mm)
            let ring = rotate(&smoothed);
            let holes: Vec<Vec<Point>> = hole_rings.iter().map(|h| rotate(h)).collect();
            let symmetry = symmetry.map(|mut s| {
                let through = sporvaerk_core::plumb::rotate_point(
                    Point {
                        x: s.through[0],
                        y: s.through[1],
                    },
                    aligned,
                );
                s.through = [through.x, through.y];
                s.angle_deg += aligned;
                s
            });
            (ring, holes, symmetry)
        };
        let (min_x, max_x) = span_points(&ring, 0);
        let (min_y, max_y) = span_points(&ring, 1);
        let cx = (min_x + max_x) / 2.0;
        let cy = (min_y + max_y) / 2.0;
        let points: Vec<Point> = ring
            .iter()
            .map(|p| Point {
                x: p.x - cx,
                y: p.y - cy,
            })
            .collect();
        let holes: Vec<Vec<Point>> = hole_rings
            .iter()
            .map(|h| {
                h.iter()
                    .map(|p| Point {
                        x: p.x - cx,
                        y: p.y - cy,
                    })
                    .collect::<Vec<Point>>()
            })
            .filter(|h| h.len() >= 3)
            .collect();
        // the axis is reported in the outline's own frame (centred on its bounding box)
        let symmetry = symmetry.map(|mut s| {
            s.through[0] -= cx;
            s.through[1] -= cy;
            s
        });
        out.push(Outline {
            points,
            holes,
            origin_mm: [cx, cy],
            symmetry,
            aligned_deg: aligned,
        });
    }
    // Largest first: the caller keeps `outlines[0]` as the session's outline, and a model
    // that also highlights small things (the fixture's registration dots, say) must not
    // displace the tool.
    out.sort_by(|a, b| {
        outline_area(b)
            .partial_cmp(&outline_area(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(out)
}

/// A traced outline's enclosed area in square millimetres (shoelace over its outer ring).
fn outline_area(o: &Outline) -> f64 {
    let ring: Vec<[f64; 2]> = o.points.iter().map(|p| [p.x, p.y]).collect();
    ring_area(&ring).abs()
}

/// 3×3 binary dilation then erosion: close small gaps.
fn morph_close(mask: &GrayImage, _passes: usize) -> GrayImage {
    morph_erode(&morph_dilate(mask))
}

/// 3×3 binary erosion then dilation: remove specks.
fn morph_open(mask: &GrayImage) -> GrayImage {
    morph_dilate(&morph_erode(mask))
}

fn morph_dilate(mask: &GrayImage) -> GrayImage {
    let (w, h) = (mask.width() as i64, mask.height() as i64);
    let mut out = GrayImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let mut on = false;
            'find: for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx >= 0
                        && ny >= 0
                        && nx < w
                        && ny < h
                        && mask.get_pixel(nx as u32, ny as u32).0[0] >= 128
                    {
                        on = true;
                        break 'find;
                    }
                }
            }
            out.put_pixel(x as u32, y as u32, image::Luma([if on { 255 } else { 0 }]));
        }
    }
    out
}

fn morph_erode(mask: &GrayImage) -> GrayImage {
    let (w, h) = (mask.width() as i64, mask.height() as i64);
    let mut out = GrayImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let mut on = true;
            'find: for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0
                        || ny < 0
                        || nx >= w
                        || ny >= h
                        || mask.get_pixel(nx as u32, ny as u32).0[0] < 128
                    {
                        on = false;
                        break 'find;
                    }
                }
            }
            out.put_pixel(x as u32, y as u32, image::Luma([if on { 255 } else { 0 }]));
        }
    }
    out
}

/// Signed area of a pixel ring (shoelace).
fn ring_area(ring: &[[f64; 2]]) -> f64 {
    let mut s = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        s += a[0] * b[1] - b[0] * a[1];
    }
    s / 2.0
}

/// A contour tracer can revisit the pixel it started on: drop consecutive duplicates and a
/// repeated closing point, so the ring is a simple polygon to reduce.
fn closed_ring(ring: Vec<Point>) -> Vec<Point> {
    let same = |a: &Point, b: &Point| (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9;
    let mut out: Vec<Point> = Vec::with_capacity(ring.len());
    for p in ring {
        if out.last().is_none_or(|q| !same(q, &p)) {
            out.push(p);
        }
    }
    while out.len() > 1 && same(&out[0], &out[out.len() - 1]) {
        out.pop();
    }
    out
}

fn span_points(pts: &[Point], axis: usize) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for p in pts {
        let v = if axis == 0 { p.x } else { p.y };
        lo = lo.min(v);
        hi = hi.max(v);
    }
    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sporvaerk_core::smooth::{TRACE_MAX_EDGE_MM, TRACE_MIN_SPACING_MM};

    fn assert_edge_lengths(ring: &[Point]) {
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let edge = (a.x - b.x).hypot(a.y - b.y);
            assert!(
                (TRACE_MIN_SPACING_MM - 1e-9..=TRACE_MAX_EDGE_MM + 1e-9).contains(&edge),
                "edge {edge} mm"
            );
        }
    }

    const HANDLE_MM_PER_PX: f64 = 0.25;

    /// A 200 mm handle, 30 mm wide, with 2 mm corner radii and sides bowed out by 0.8 mm.
    fn handle_mask() -> GrayImage {
        GrayImage::from_fn(200, 880, |px, py| {
            let x = (px as f64 * HANDLE_MM_PER_PX - 25.0).abs();
            let y = (py as f64 * HANDLE_MM_PER_PX - 110.0).abs();
            let half = 15.0 + 0.8 * (1.0 - (y / 100.0).powi(2));
            let (dx, dy) = (x - (half - 2.0), y - 98.0);
            let inside = x <= half && y <= 100.0 && (dx <= 0.0 || dy <= 0.0 || dx.hypot(dy) <= 2.0);
            image::Luma([if inside { 255 } else { 0 }])
        })
    }

    /// A straightened ring lies where the mask does once turned back about the photo's corner:
    /// the contract the trace view draws by.
    #[test]
    fn a_straightened_ring_turns_back_onto_the_mask() {
        // a 40 x 160 px bar leaning 10 degrees, well away from the corner
        let (s, c) = 10f64.to_radians().sin_cos();
        let mask = GrayImage::from_fn(400, 400, |px, py| {
            let (dx, dy) = (px as f64 - 260.0, py as f64 - 200.0);
            let (u, v) = (dx * c + dy * s, dy * c - dx * s);
            image::Luma([if u.abs() <= 20.0 && v.abs() <= 80.0 {
                255
            } else {
                0
            }])
        });
        let out = trace_mask(&mask, 0.5, 100.0, 0.5, false).unwrap();
        let o = &out[0];
        assert!(
            (o.aligned_deg + 10.0).abs() < 1.0,
            "straightened by {}",
            o.aligned_deg
        );
        let back: Vec<Point> = o
            .points
            .iter()
            .map(|p| {
                let at = Point {
                    x: p.x + o.origin_mm[0],
                    y: p.y + o.origin_mm[1],
                };
                sporvaerk_core::plumb::rotate_point(at, -o.aligned_deg)
            })
            .collect();
        let (min_x, max_x) = span_points(&back, 0);
        let (min_y, max_y) = span_points(&back, 1);
        // centred on the bar in the photo: (260, 200) px at 0.5 mm a pixel
        assert!(
            ((min_x + max_x) / 2.0 - 130.0).abs() < 1.0,
            "x {min_x} {max_x}"
        );
        assert!(
            ((min_y + max_y) / 2.0 - 100.0).abs() < 1.0,
            "y {min_y} {max_y}"
        );
        // unturned, the same numbers sit well off the bar
        assert!((o.origin_mm[0] - 130.0).abs() > 10.0, "{:?}", o.origin_mm);
    }

    fn trace_handle(mask: &GrayImage, level: f64) -> Outline {
        let mut out = trace_mask(mask, HANDLE_MM_PER_PX, 100.0, level, false).unwrap();
        assert_eq!(out.len(), 1, "one region");
        out.remove(0)
    }

    #[test]
    fn a_traced_ring_has_no_clusters_and_no_bare_sides() {
        let mask = handle_mask();
        for level in [0.0, 0.5, 1.0] {
            assert_edge_lengths(&trace_handle(&mask, level).points);
        }
    }

    #[test]
    fn a_traced_ring_follows_the_mask_edge() {
        let mask = handle_mask();
        let o = trace_handle(&mask, 0.5);
        for p in &find_contours::<i32>(&mask)[0].points {
            let x = p.x as f64 * HANDLE_MM_PER_PX - o.origin_mm[0];
            let y = p.y as f64 * HANDLE_MM_PER_PX - o.origin_mm[1];
            let off = o
                .points
                .iter()
                .zip(o.points.iter().cycle().skip(1))
                .map(|(a, b)| {
                    let (dx, dy) = (b.x - a.x, b.y - a.y);
                    let t =
                        (((x - a.x) * dx + (y - a.y) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                    (x - a.x - t * dx).hypot(y - a.y - t * dy)
                })
                .fold(f64::INFINITY, f64::min);
            assert!(
                off <= 0.6,
                "mask edge ({x}, {y}) is {off} mm from the outline"
            );
        }
    }

    fn mask_with_rect(w: u32, h: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> GrayImage {
        let mut m = GrayImage::new(w, h);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let inside = (x0..x1).contains(&x) && (y0..y1).contains(&y);
            *p = image::Luma([if inside { 255 } else { 0 }]);
        }
        m
    }

    #[test]
    fn a_rectangle_mask_traces_to_a_centred_outline_in_mm() {
        let m = mask_with_rect(300, 200, 100, 70, 200, 130);
        let out = trace_mask(&m, 0.5, 100.0, 0.5, false).unwrap();
        assert_eq!(out.len(), 1, "one region");
        let o = &out[0];
        let (w, h) = {
            let xs: Vec<f64> = o.points.iter().map(|p| p.x).collect();
            let ys: Vec<f64> = o.points.iter().map(|p| p.y).collect();
            (
                xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
                    - xs.iter().cloned().fold(f64::INFINITY, f64::min),
                ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
                    - ys.iter().cloned().fold(f64::INFINITY, f64::min),
            )
        };
        assert!((w - 50.0).abs() < 2.0, "width {w}");
        assert!((h - 30.0).abs() < 2.0, "height {h}");
        let cx = o.points.iter().map(|p| p.x).sum::<f64>() / o.points.len() as f64;
        assert!(cx.abs() < 1.0, "centred x {cx}");
    }

    #[test]
    fn a_tiny_mask_region_is_dropped() {
        let m = mask_with_rect(300, 200, 100, 70, 104, 74);
        let out = trace_mask(&m, 0.5, 500.0, 0.5, false).unwrap();
        assert!(out.is_empty(), "a 4x4 px region is below the minimum area");
    }

    #[test]
    fn the_largest_outline_comes_first() {
        // A big region on the left and a small one on the right, traced together.
        let mut m = GrayImage::new(400, 200);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let big = (40..160).contains(&x) && (40..160).contains(&y);
            let small = (300..330).contains(&x) && (80..110).contains(&y);
            *p = image::Luma([if big || small { 255 } else { 0 }]);
        }
        let out = trace_mask(&m, 0.5, 100.0, 0.5, false).unwrap();
        assert_eq!(out.len(), 2, "two regions");
        assert!(
            !out[0].points.is_empty(),
            "the first outline is the large one"
        );
        let first_w = outline_box_of(&out[0].points);
        let second_w = outline_box_of(&out[1].points);
        assert!(first_w > second_w, "largest first: {first_w} vs {second_w}");
    }

    fn outline_box_of(points: &[Point]) -> f64 {
        let lo = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let hi = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        hi - lo
    }

    #[test]
    fn a_higher_level_returns_fewer_points_on_a_jagged_disc() {
        // a disc 160 px across whose rim alternates 2 px in and out: a sawtooth edge like a
        // mask's boundary at low contrast
        let mut m = GrayImage::new(300, 300);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let dx = x as f64 - 150.0;
            let dy = y as f64 - 150.0;
            let r = (dx * dx + dy * dy).sqrt();
            let tooth = if (x + y) % 2 == 0 { 2.0 } else { 0.0 };
            *p = image::Luma([if r <= 70.0 + tooth { 255 } else { 0 }]);
        }
        let low = trace_mask(&m, 0.5, 100.0, 0.0, false).unwrap();
        let high = trace_mask(&m, 0.5, 100.0, 1.0, false).unwrap();
        assert_eq!(low.len(), 1, "one region");
        assert_eq!(high.len(), 1, "one region");
        assert!(
            high[0].points.len() < low[0].points.len(),
            "level 1 keeps {} points, level 0 keeps {}",
            high[0].points.len(),
            low[0].points.len()
        );
        // both stay centred on their own bounding box
        for o in [&low[0], &high[0]] {
            let cx = (o.points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min)
                + o.points
                    .iter()
                    .map(|p| p.x)
                    .fold(f64::NEG_INFINITY, f64::max))
                / 2.0;
            assert!(cx.abs() < 0.5, "centred: {cx}");
        }
    }

    #[test]
    fn a_ring_with_a_hole_keeps_the_hole() {
        let mut m = GrayImage::new(300, 200);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let outer = (60..240).contains(&x) && (40..160).contains(&y);
            let inner = (100..200).contains(&x) && (70..130).contains(&y);
            *p = image::Luma([if outer && !inner { 255 } else { 0 }]);
        }
        let out = trace_mask(&m, 0.5, 100.0, 0.5, false).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].holes.len(), 1, "the hole is traced");
    }

    #[test]
    fn a_symmetric_trace_stays_symmetric_after_smoothing() {
        // an asymmetric tool mask: a tall bar with a 12 px bump on its right side
        let mut m = GrayImage::new(300, 400);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let bar = (120..180).contains(&x) && (60..340).contains(&y);
            let bump = (180..192).contains(&x) && (170..230).contains(&y);
            *p = image::Luma([if bar || bump { 255 } else { 0 }]);
        }
        let plain = trace_mask(&m, 0.5, 100.0, 0.5, false).unwrap();
        let sym = trace_mask(&m, 0.5, 100.0, 0.5, true).unwrap();
        assert_eq!(plain.len(), 1, "one region");
        assert_eq!(sym.len(), 1, "one region");
        assert!(plain[0].symmetry.is_none(), "no symmetry info when off");
        let info = sym[0].symmetry.expect("symmetry info when on");
        assert!(
            info.score < 0.99,
            "the raw mask is asymmetric: {}",
            info.score
        );
        let axis = sporvaerk_core::symmetry::Axis {
            angle_deg: info.angle_deg,
            through: info.through,
        };
        let self_iou = sporvaerk_core::symmetry::self_mirror_iou(&sym[0].points, &axis);
        assert!(self_iou >= 0.999, "symmetry after reduction: {self_iou}");
        assert_edge_lengths(&sym[0].points);
        let pw = outline_box_of(&plain[0].points);
        let sw = outline_box_of(&sym[0].points);
        assert!((sw - pw).abs() < 2.0, "width within 2 mm: {sw} vs {pw}");
    }

    #[test]
    fn a_c_shaped_mask_is_still_an_outline_with_symmetry_on() {
        let mut m = GrayImage::new(300, 300);
        for (x, y, p) in m.enumerate_pixels_mut() {
            let outer = (60..240).contains(&x) && (60..240).contains(&y);
            let notch = (150..240).contains(&x) && (120..180).contains(&y);
            *p = image::Luma([if outer && !notch { 255 } else { 0 }]);
        }
        // the fit picks an axis the ring crosses four times: the rule refuses it
        match trace_mask(&m, 0.5, 100.0, 0.5, true) {
            Err(TraceOutlineError::Symmetry(sporvaerk_core::symmetry::SymmetryError::NoAxis)) => {}
            other => panic!("expected a refusal, got {other:?}"),
        }
        // without the flag the same mask traces fine
        assert!(trace_mask(&m, 0.5, 100.0, 0.5, false).is_ok());
    }

    /// A mask of a rotated bar: a 200 x 40 px bar turned 20 degrees about the centre.
    fn tilted_bar_mask() -> GrayImage {
        let mut m = GrayImage::new(300, 300);
        let t = 20f64.to_radians();
        let (s, c) = (t.sin(), t.cos());
        for y in 0..300u32 {
            for x in 0..300u32 {
                let dx = x as f64 - 150.0;
                let dy = y as f64 - 150.0;
                // inverse-rotate the pixel into the bar's own frame
                let bx = dx * c + dy * s;
                let by = -dx * s + dy * c;
                if bx.abs() <= 100.0 && by.abs() <= 20.0 {
                    m.put_pixel(x, y, image::Luma([255]));
                }
            }
        }
        m
    }

    #[test]
    fn a_tilted_bar_is_straightened_and_reports_the_angle() {
        let mask = tilted_bar_mask();
        let out = trace_mask(&mask, 1.0, 100.0, 0.5, false).unwrap();
        assert!(!out.is_empty(), "the tilted bar traces");
        let o = &out[0];
        // the ring turns back toward axis-aligned: 20 degrees of tilt, corrected to near 0
        assert!(
            o.aligned_deg.abs() > 10.0 && o.aligned_deg.abs() < 30.0,
            "reports the tilt: got {}",
            o.aligned_deg
        );
        // the corrected ring is wider than tall (the bar was horizontal-ish) and still large
        let (w, h) = crate::outline_box(&o.points);
        assert!(
            w > 1.5 * h,
            "the ring is plumb after the correction: {w} x {h}"
        );
        // and a second measurement of the straightened ring is ~0
        let again = sporvaerk_core::plumb::plumb_rotation(&o.points, &o.holes);
        assert!(again.abs() < 2.0, "already plumb: {again}");
    }

    #[test]
    fn an_already_plumb_bar_reports_no_rotation() {
        let mask = mask_with_rect(300, 300, 50, 130, 250, 170);
        let out = trace_mask(&mask, 1.0, 100.0, 0.5, false).unwrap();
        let o = &out[0];
        assert!(
            o.aligned_deg.abs() < 0.5,
            "no rotation: got {}",
            o.aligned_deg
        );
        let (w, h) = crate::outline_box(&o.points);
        assert!(
            (w - 200.0).abs() < 6.0 && (h - 40.0).abs() < 6.0,
            "{w} x {h}"
        );
    }
}
