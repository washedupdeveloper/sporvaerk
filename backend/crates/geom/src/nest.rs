//! Multi-tool nesting: pack several tools' pockets into the smallest bin the auto-size rule
//! allows. One greedy pass: tools sorted by pocket
//! area descending, each placed in the quarter turn (0/90/180/270°) and on the first lattice
//! or contact position that keeps the grid smallest (preferring the smaller bounding box),
//! then polished on a 0.1 mm lattice. Tools never overlap: a candidate is rejected when its
//! footprint — the pocket grown by `padding / 2` — intersects a placed footprint.

use crate::bridge::offset_rings;
use crate::spec::{BinSpec, DepthProfile, Pocket, ProfileStation};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::Vec2;
use sporvaerk_core::{Point, ThicknessStation, auto_size, fraction_stations};

/// The quarter turns the packer tries, in this order.
pub const ANGLES: [f64; 4] = [0.0, 90.0, 180.0, 270.0];
/// The coarse lattice step the packer scans, mm.
pub const COARSE_STEP_MM: f64 = 2.0;
/// The fine polish step, mm.
pub const FINE_STEP_MM: f64 = 0.1;

/// One tool offered to the packer.
#[derive(Clone, Debug)]
pub struct NestTool<'a> {
    pub id: i64,
    pub outline: &'a [Point],
    pub holes: &'a [Vec<Point>],
    /// Fit clearance: the pocket outline is grown by this.
    pub clearance: f64,
    /// Whether the outline is smoothed before the clearance is grown.
    pub smoothed: bool,
    pub smooth_level: f64,
    pub depth_override: Option<f64>,
    /// The stored thickness profile: stations, axis in the tool frame, depth step.
    pub profile: Option<(&'a [ThicknessStation], f64, f64)>,
}

/// One placed tool: the quarter turn it was placed at and the pocket to cut.
#[derive(Clone, Debug)]
pub struct NestResult {
    pub id: i64,
    pub rotation: f64,
    pub pocket: Pocket,
}

/// What the packer produced: the results in input order and the grid they fit.
#[derive(Clone, Debug)]
pub struct NestLayout {
    pub results: Vec<NestResult>,
    pub grid_x: f64,
    pub grid_y: f64,
}

/// The pocket outline of one tool in its own frame (y up, unrotated): smoothed or simplified,
/// then grown by the clearance.
fn pocket_rings(tool: &NestTool) -> Option<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
    let prepared = crate::smooth::prepare_outline(tool.outline, tool.smoothed, tool.smooth_level);
    if prepared.len() < 3 {
        return None;
    }
    let ring: Vec<Vec2> = prepared.iter().map(|p| Vec2::new(p.x, p.y)).collect();
    let holes: Vec<Vec<Vec2>> = tool
        .holes
        .iter()
        .filter(|h| h.len() >= 3)
        .map(|h| h.iter().map(|p| Vec2::new(p.x, p.y)).collect())
        .collect();
    offset_rings(&ring, &holes, tool.clearance)
}

/// A section for a ring set, winding normalised so the Positive fill sees a region.
pub fn section_of(outer: &[Vec2], holes: &[Vec<Vec2>]) -> CrossSection {
    let mut rings: Vec<Vec<Vec2>> = Vec::new();
    rings.push(outer.to_vec());
    for h in holes {
        rings.push(h.clone());
    }
    let rings = crate::smooth::normalise_rings(&rings);
    CrossSection::new(rings)
}

/// Rotate points about their mean (the bin editor's rotation handle), the legacy rule.
fn rotate_about_mean(pts: &[Vec2], angle_deg: f64) -> Vec<Vec2> {
    let mean_x = pts.iter().map(|p| p.x).sum::<f64>() / pts.len() as f64;
    let mean_y = pts.iter().map(|p| p.y).sum::<f64>() / pts.len() as f64;
    let rad = angle_deg.to_radians();
    let (s, c) = (rad.sin(), rad.cos());
    pts.iter()
        .map(|p| {
            let dx = p.x - mean_x;
            let dy = p.y - mean_y;
            Vec2::new(mean_x + dx * c - dy * s, mean_y + dx * s + dy * c)
        })
        .collect()
}

fn bounds_of(pts: &[Vec2]) -> (f64, f64, f64, f64) {
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for p in pts {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    (x0, y0, x1, y1)
}

fn shift(pts: &[Vec2], dx: f64, dy: f64) -> Vec<Vec2> {
    pts.iter().map(|p| Vec2::new(p.x + dx, p.y + dy)).collect()
}

/// One of the four quarter turns of a tool, normalised to the origin.
struct Variant {
    angle: f64,
    rings: (Vec<Vec2>, Vec<Vec<Vec2>>),
    footprint: CrossSection,
    bounds: (f64, f64, f64, f64),
    area: f64,
}

struct Placed {
    tool: usize,
    variant: usize,
    x: f64,
    y: f64,
}

/// A bounding box: (x0, y0, x1, y1).
type Bounds = (f64, f64, f64, f64);

/// An extra unplaced candidate: its rotation variant, x, y and its own bounds.
type Extra = (usize, f64, f64, Bounds);

/// A group's bounding box with an optional extra candidate.
fn group_bounds(variants: &[Vec<Variant>], placed: &[Placed], extra: Option<Extra>) -> Bounds {
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for p in placed {
        let b = variants[p.tool][p.variant].bounds;
        x0 = x0.min(b.0 + p.x);
        y0 = y0.min(b.1 + p.y);
        x1 = x1.max(b.2 + p.x);
        y1 = y1.max(b.3 + p.y);
    }
    if let Some((_, x, y, b)) = extra {
        x0 = x0.min(b.0 + x);
        y0 = y0.min(b.1 + y);
        x1 = x1.max(b.2 + x);
        y1 = y1.max(b.3 + y);
    }
    (x0, y0, x1, y1)
}

/// Cells and bounding-box area a group needs: cells first, then the tighter box.
fn score_of(bounds: (f64, f64, f64, f64), padding: f64, inset: f64) -> (i64, i64) {
    let (gx, gy) = auto_size(bounds.2 - bounds.0, bounds.3 - bounds.1, inset, padding);
    (
        (gx.ceil() as i64) * (gy.ceil() as i64),
        ((bounds.2 - bounds.0) * (bounds.3 - bounds.1) * 1000.0).round() as i64,
    )
}

/// Pack the tools: results in input order, or None when a tool has no usable outline or
/// cannot be placed.
pub fn nest_placed_tools(tools: &[NestTool], padding: f64, inset: f64) -> Option<NestLayout> {
    if tools.is_empty() {
        return None;
    }
    let padding = padding.max(0.0);

    let mut variants: Vec<Vec<Variant>> = Vec::with_capacity(tools.len());
    for tool in tools {
        let rings = pocket_rings(tool)?;
        let mut row = Vec::with_capacity(ANGLES.len());
        for angle in ANGLES {
            let outer = rotate_about_mean(&rings.0, angle);
            let holes: Vec<Vec<Vec2>> = rings
                .1
                .iter()
                .map(|h| rotate_about_mean(h, angle))
                .collect();
            let (x0, y0, _, _) = bounds_of(&outer);
            let outer = shift(&outer, -x0, -y0);
            let holes: Vec<Vec<Vec2>> = holes.iter().map(|h| shift(h, -x0, -y0)).collect();
            let pocket = section_of(&outer, &holes);
            let footprint = if padding > 0.0 {
                pocket.offset_with_params(padding / 2.0, 2, 5.0, 0)
            } else {
                pocket.clone()
            };
            row.push(Variant {
                angle,
                bounds: bounds_of(&outer),
                area: pocket.area(),
                rings: (outer, holes),
                footprint,
            });
        }
        variants.push(row);
    }

    // order: largest pocket area first
    let mut order: Vec<usize> = (0..tools.len()).collect();
    order.sort_by(|&a, &b| {
        variants[b][0]
            .area
            .partial_cmp(&variants[a][0].area)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // the largest tool: the rotation with the best score, lower angle on ties
    let first = order[0];
    let mut best: Option<((i64, i64, i64), usize)> = None;
    for (vi, v) in variants[first].iter().enumerate() {
        let (cells, area) = score_of(v.bounds, padding, inset);
        let key = (cells, area, v.angle as i64);
        if best.as_ref().is_none_or(|b| key < b.0) {
            best = Some((key, vi));
        }
    }
    let (_, vi) = best?;
    let mut placed: Vec<Placed> = vec![Placed {
        tool: first,
        variant: vi,
        x: 0.0,
        y: 0.0,
    }];

    for &ti in order.iter().skip(1) {
        let (minx, miny, maxx, maxy) = group_bounds(&variants, &placed, None);
        let mut placed_fp: Vec<CrossSection> = Vec::with_capacity(placed.len());
        for p in &placed {
            let fp = variants[p.tool][p.variant]
                .footprint
                .translate(Vec2::new(p.x, p.y));
            placed_fp.push(fp);
        }
        let placed_bounds: Vec<(f64, f64, f64, f64)> = placed_fp
            .iter()
            .map(|s| {
                let b = s.bounds();
                (b.min.x, b.min.y, b.max.x, b.max.y)
            })
            .collect();

        let gap = padding + 0.01;
        let mut best_move: Option<((i64, i64), usize, f64, f64)> = None;
        for (vi, v) in variants[ti].iter().enumerate() {
            let (bx0, by0, bx1, by1) = v.bounds;
            let cw = bx1 - bx0;
            let ch = by1 - by0;

            // candidate positions: the exact contact positions plus a 2 mm lattice
            let mut xs: Vec<f64> = vec![minx - cw - gap, maxx + gap];
            let mut ys: Vec<f64> = vec![miny - ch - gap, maxy + gap];
            for b in &placed_bounds {
                xs.push(b.0 - cw - gap);
                xs.push(b.2 + gap);
                ys.push(b.1 - ch - gap);
                ys.push(b.3 + gap);
            }
            let mut xx = ((minx - cw - gap) / COARSE_STEP_MM).floor() * COARSE_STEP_MM;
            while xx <= maxx + gap {
                xs.push(xx);
                xx += COARSE_STEP_MM;
            }
            let mut yy = ((miny - ch - gap) / COARSE_STEP_MM).floor() * COARSE_STEP_MM;
            while yy <= maxy + gap {
                ys.push(yy);
                yy += COARSE_STEP_MM;
            }

            let mut ranked: Vec<((i64, i64), f64, f64)> = Vec::with_capacity(xs.len() * ys.len());
            for &x in &xs {
                for &y in &ys {
                    let bounds = group_bounds(&variants, &placed, Some((ti, x, y, v.bounds)));
                    ranked.push((score_of(bounds, padding, inset), x, y));
                }
            }
            ranked.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                    .then(a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal))
            });
            for (score, x, y) in ranked {
                if let Some(bm) = &best_move
                    && score >= bm.0
                {
                    break;
                }
                let moved = v.footprint.translate(Vec2::new(x, y));
                if placed_fp.iter().all(|p| p.intersection(&moved).is_empty()) {
                    best_move = Some((score, vi, x, y));
                    break;
                }
            }
        }
        let (_, vi, mut x, mut y) = best_move?;

        // fine polish on the 0.1 mm lattice: accept a nudge only when it improves the score
        loop {
            let current = score_of(
                group_bounds(
                    &variants,
                    &placed,
                    Some((ti, x, y, variants[ti][vi].bounds)),
                ),
                padding,
                inset,
            );
            let mut step = None;
            for (ddx, ddy) in [
                (FINE_STEP_MM, 0.0),
                (-FINE_STEP_MM, 0.0),
                (0.0, FINE_STEP_MM),
                (0.0, -FINE_STEP_MM),
            ] {
                let (nx, ny) = (x + ddx, y + ddy);
                let moved = variants[ti][vi].footprint.translate(Vec2::new(nx, ny));
                if placed_fp.iter().any(|p| !p.intersection(&moved).is_empty()) {
                    continue;
                }
                let s = score_of(
                    group_bounds(
                        &variants,
                        &placed,
                        Some((ti, nx, ny, variants[ti][vi].bounds)),
                    ),
                    padding,
                    inset,
                );
                if s < current {
                    step = Some((nx, ny));
                    break;
                }
            }
            match step {
                Some((nx, ny)) => {
                    x = nx;
                    y = ny;
                }
                None => break,
            }
        }
        placed.push(Placed {
            tool: ti,
            variant: vi,
            x,
            y,
        });
    }

    // centre the pocket bounding box in the minimal grid
    let (minx, miny, maxx, maxy) = group_bounds(&variants, &placed, None);
    let (gx, gy) = auto_size(maxx - minx, maxy - miny, inset, padding);
    let off_x = gx * 42.0 / 2.0 - (minx + maxx) / 2.0;
    let off_y = gy * 42.0 / 2.0 - (miny + maxy) / 2.0;

    // results in input order; the pocket frame is the layout frame (y down)
    let mut out: Vec<Option<NestResult>> = (0..tools.len()).map(|_| None).collect();
    for p in &placed {
        let v = &variants[p.tool][p.variant];
        // the bag frame is y-up; the generator's layout frame is y-down from the bin's top
        // edge, so a y value is measured down from the grid's full height
        let grid_h = gy * 42.0;
        let map = |q: &Vec2| Point {
            x: q.x + p.x + off_x,
            y: grid_h - (q.y + p.y + off_y),
        };
        let outer: Vec<Point> = v.rings.0.iter().map(map).collect();
        let holes: Vec<Vec<Point>> = v
            .rings
            .1
            .iter()
            .map(|h| h.iter().map(map).collect())
            .collect();
        let tool = &tools[p.tool];
        let profile = tool.profile.and_then(|(stations, axis_deg, step_mm)| {
            if stations.is_empty() {
                return None;
            }
            let fr = fraction_stations(axis_deg, stations, tool.outline);
            let t_max = stations
                .iter()
                .map(|s| s.thickness_mm)
                .fold(0.0_f64, f64::max);
            Some(DepthProfile {
                axis_deg: axis_deg + v.angle,
                t_max,
                step_mm,
                stations: fr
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
        out[p.tool] = Some(NestResult {
            id: tool.id,
            rotation: v.angle % 360.0,
            pocket: Pocket {
                points: outer,
                holes,
                depth_override: tool.depth_override,
                profile,
                finger_holes: Vec::new(),
            },
        });
    }
    Some(NestLayout {
        results: out.into_iter().collect::<Option<Vec<_>>>()?,
        grid_x: gx,
        grid_y: gy,
    })
}

/// The bin spec the packer's layout is cut into.
pub fn layout_spec(grid_x: f64, grid_y: f64, mut base: BinSpec) -> BinSpec {
    base.grid_x = grid_x;
    base.grid_y = grid_y;
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect40x20() -> Vec<Point> {
        vec![
            Point { x: -20.0, y: -10.0 },
            Point { x: 20.0, y: -10.0 },
            Point { x: 20.0, y: 10.0 },
            Point { x: -20.0, y: 10.0 },
        ]
    }

    fn tool(id: i64, outline: &[Point]) -> NestTool<'_> {
        NestTool {
            id,
            outline,
            holes: &[],
            clearance: 1.0,
            smoothed: false,
            smooth_level: 0.5,
            depth_override: None,
            profile: None,
        }
    }

    fn pocket_bounds(p: &Pocket) -> (f64, f64, f64, f64) {
        let xs: Vec<f64> = p.points.iter().map(|q| q.x).collect();
        let ys: Vec<f64> = p.points.iter().map(|q| q.y).collect();
        (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        )
    }

    #[test]
    fn two_tools_nest_into_a_three_by_one_grid() {
        // placing two 40 x 20 tools (clearance 1, padding 0, inset 1.6) into
        // rectangles: grid 3 x 1, both at rotation 0, a at x 64.005..104.005, b at
        // 21.995..61.995, both y 11..31.
        let outline = rect40x20();
        let a = tool(1, &outline);
        let b = tool(2, &outline);
        let layout = nest_placed_tools(&[a, b], 0.0, 1.6).unwrap();
        assert_eq!((layout.grid_x, layout.grid_y), (3.0, 1.0));
        let ra = &layout.results[0];
        let rb = &layout.results[1];
        assert_eq!((ra.id, rb.id), (1, 2));
        assert_eq!((ra.rotation, rb.rotation), (0.0, 0.0));
        let (ax0, ax1, ay0, ay1) = pocket_bounds(&ra.pocket);
        let (bx0, bx1, by0, by1) = pocket_bounds(&rb.pocket);
        // the placement result points are the outline; the pocket is that outline grown by the
        // 1 mm clearance on every side (a: 64.005..104.005 -> 63.005..105.005)
        assert!((ax0 - 63.005).abs() < 0.01, "a x0 {ax0}");
        assert!((ax1 - 105.005).abs() < 0.01, "a x1 {ax1}");
        assert!((bx0 - 20.995).abs() < 0.01, "b x0 {bx0}");
        assert!((bx1 - 62.995).abs() < 0.01, "b x1 {bx1}");
        assert!((ay0 - 10.0).abs() < 0.01, "a y0 {ay0}");
        assert!((ay1 - 32.0).abs() < 0.01, "a y1 {ay1}");
        assert!((by0 - 10.0).abs() < 0.01, "b y0 {by0}");
        assert!((by1 - 32.0).abs() < 0.01, "b y1 {by1}");
    }

    #[test]
    fn nested_pockets_keep_their_padding_and_never_overlap() {
        let outline = rect40x20();
        let a = tool(1, &outline);
        let b = tool(2, &outline);
        let layout = nest_placed_tools(&[a, b], 2.0, 1.6).unwrap();
        let section = |r: &NestResult| {
            let pts: Vec<Vec2> = r
                .pocket
                .points
                .iter()
                .map(|p| Vec2::new(p.x, p.y))
                .collect();
            section_of(&pts, &[])
        };
        let sa = section(&layout.results[0]);
        let sb = section(&layout.results[1]);
        // grown by 1 mm each, the two pockets must still not touch: the gap is at least 2 mm
        let overlap = sa
            .offset_with_params(1.0, 2, 5.0, 0)
            .intersection(&sb)
            .area();
        assert!(
            overlap <= 1e-6,
            "pockets closer than the 2 mm padding: {overlap}"
        );
    }

    #[test]
    fn every_placed_pocket_stays_inside_its_grid() {
        let outline = rect40x20();
        let a = tool(1, &outline);
        let b = tool(2, &outline);
        let c = tool(3, &outline);
        let layout = nest_placed_tools(&[a, b, c], 0.0, 1.6).unwrap();
        assert_eq!(layout.results.len(), 3);
        for r in &layout.results {
            for p in &r.pocket.points {
                assert!(p.x >= 0.0 && p.x <= layout.grid_x * 42.0, "x {}", p.x);
                assert!(p.y >= 0.0 && p.y <= layout.grid_y * 42.0, "y {}", p.y);
            }
        }
    }

    #[test]
    fn one_long_tool_lays_flat_and_takes_two_cells() {
        // 60 x 12: flat needs 60 + 3.2 + 0.5 = 63.7 mm -> 2 cells; turned it is 2 tall x 1
        // wide, the same cell count, so the lower angle (0) wins
        let long: Vec<Point> = vec![
            Point { x: -30.0, y: -6.0 },
            Point { x: 30.0, y: -6.0 },
            Point { x: 30.0, y: 6.0 },
            Point { x: -30.0, y: 6.0 },
        ];
        let a = tool(1, &long);
        let layout = nest_placed_tools(&[a], 0.0, 1.6).unwrap();
        assert_eq!(layout.results[0].rotation, 0.0);
        assert_eq!((layout.grid_x, layout.grid_y), (2.0, 1.0));
    }

    #[test]
    fn no_tools_makes_no_layout() {
        assert!(nest_placed_tools(&[], 0.0, 1.6).is_none());
    }
}
