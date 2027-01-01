//! The tool margin: the band of material kept around every placed tool.
//!
//! A tool's margin footprint is its pocket grown by half the margin, so two tools share the
//! band — a gap of exactly the margin between their pockets puts the two footprints face to
//! face — and no footprint may overlap another tool's footprint or leave the bin interior
//! (the wall keep-out the outer margin sets). The rules are pure translations of the pockets:
//! the layout route shifts the placements by the shifts this module answers.

use crate::spec::Pocket;
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::Vec2;
use sporvaerk_core::Point;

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

/// The pocket grown by `half` on every side (miter joins, the join the clearance offset
/// takes), in the pocket's own frame. None when the pocket or its offset is empty.
pub fn margin_footprint(points: &[Point], half: f64) -> Option<CrossSection> {
    if points.len() < 3 {
        return None;
    }
    let mut ring: Vec<Vec2> = points.iter().map(|p| Vec2::new(p.x, p.y)).collect();
    if signed_area(&ring) < 0.0 {
        ring.reverse();
    }
    let cs = CrossSection::new(vec![ring]);
    if cs.area() <= 0.0 {
        return None;
    }
    if half <= 0.0 {
        return Some(cs);
    }
    let grown = cs.offset_with_params(half, 2, 5.0, 0);
    if grown.area() <= 0.0 {
        None
    } else {
        Some(grown)
    }
}

/// The pocket's margin footprint as its outer ring in the layout frame, for a preview that
/// draws the band. None when the pocket has no footprint.
pub fn margin_ring(points: &[Point], half: f64) -> Option<Vec<Point>> {
    let cs = margin_footprint(points, half)?;
    let polys = cs.to_polygons();
    let outer = polys.into_iter().next()?;
    if outer.len() < 3 {
        return None;
    }
    Some(
        outer
            .into_iter()
            .map(|v| Point { x: v.x, y: v.y })
            .collect(),
    )
}

/// Shift a box `[min, max]` inside `[lo, hi]`: the smallest move that does it, or centred when
/// the box is larger than the span (the rule the wall keep-out clamp uses).
fn axis_push(lo: f64, hi: f64, min: f64, max: f64) -> f64 {
    if lo - min <= hi - max {
        0.0_f64.max(lo - min).min(hi - max)
    } else {
        ((lo + hi) - (min + max)) / 2.0
    }
}

fn box_centre(cs: &CrossSection) -> (f64, f64) {
    let b = cs.bounds();
    ((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0)
}

fn overlaps(a: &CrossSection, b: &CrossSection) -> bool {
    a.intersection(b).area() > 1e-9
}

/// How far to move `b` away from `a` along the line of their centres so they stop overlapping:
/// the smallest such move, by bisection. None when they already are disjoint.
fn separate(a: &CrossSection, b: &CrossSection) -> Option<(f64, f64)> {
    if !overlaps(a, b) {
        return None;
    }
    let (ax, ay) = box_centre(a);
    let (bx, by) = box_centre(b);
    let (mut ux, mut uy) = (bx - ax, by - ay);
    let len = (ux * ux + uy * uy).sqrt();
    if len < 1e-9 {
        // exactly on top of each other: push the second one down the board
        ux = 0.0;
        uy = 1.0;
    } else {
        ux /= len;
        uy /= len;
    }
    let ab = a.bounds();
    let bb = b.bounds();
    let span = ((ab.max.x - ab.min.x) + (bb.max.x - bb.min.x))
        .hypot((ab.max.y - ab.min.y) + (bb.max.y - bb.min.y));
    let at = |t: f64| b.translate(Vec2::new(ux * t, uy * t));
    let mut hi = span.max(1.0);
    let mut guard = 0;
    while overlaps(a, &at(hi)) && guard < 40 {
        hi *= 2.0;
        guard += 1;
    }
    let mut lo = 0.0;
    for _ in 0..28 {
        let mid = (lo + hi) / 2.0;
        if overlaps(a, &at(mid)) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some((ux * hi, uy * hi))
}

/// The shifts that give every pocket its margin: each pocket's footprint (the pocket grown by
/// `padding / 2`) inside `interior` when given, and no two footprints overlapping. Returns
/// None when they cannot be settled in 64 passes.
pub fn tool_margin_shifts(
    pockets: &[Pocket],
    padding: f64,
    interior: Option<(f64, f64, f64, f64)>,
) -> Option<Vec<(f64, f64)>> {
    if pockets.is_empty() {
        return Some(Vec::new());
    }
    let half = padding.max(0.0) / 2.0;
    let base: Vec<CrossSection> = pockets
        .iter()
        .map(|p| margin_footprint(&p.points, half))
        .collect::<Option<Vec<_>>>()?;
    let mut shifts = vec![(0.0_f64, 0.0_f64); pockets.len()];
    for _pass in 0..32 {
        let mut moved = false;
        for j in 0..base.len() {
            // keep this footprint inside the interior
            if let Some((lo_x, lo_y, hi_x, hi_y)) = interior {
                let cur = base[j].translate(Vec2::new(shifts[j].0, shifts[j].1));
                let b = cur.bounds();
                let dx = axis_push(lo_x, hi_x, b.min.x, b.max.x);
                let dy = axis_push(lo_y, hi_y, b.min.y, b.max.y);
                if dx.abs() > 1e-9 || dy.abs() > 1e-9 {
                    shifts[j].0 += dx;
                    shifts[j].1 += dy;
                    moved = true;
                }
            }
            // move it clear of every earlier pocket: the earlier one is the anchor, so a tool
            // dropped onto another is the one that gives way
            for i in 0..j {
                let a = base[i].translate(Vec2::new(shifts[i].0, shifts[i].1));
                let b = base[j].translate(Vec2::new(shifts[j].0, shifts[j].1));
                if let Some((dx, dy)) = separate(&a, &b) {
                    shifts[j].0 += dx;
                    shifts[j].1 += dy;
                    moved = true;
                }
            }
        }
        if !moved {
            return Some(shifts);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(cx: f64, cy: f64, w: f64, h: f64) -> Pocket {
        Pocket {
            points: vec![
                Point {
                    x: cx - w / 2.0,
                    y: cy - h / 2.0,
                },
                Point {
                    x: cx + w / 2.0,
                    y: cy - h / 2.0,
                },
                Point {
                    x: cx + w / 2.0,
                    y: cy + h / 2.0,
                },
                Point {
                    x: cx - w / 2.0,
                    y: cy + h / 2.0,
                },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: Vec::new(),
        }
    }

    fn shifted(p: &Pocket, d: (f64, f64)) -> Vec<Point> {
        p.points
            .iter()
            .map(|q| Point {
                x: q.x + d.0,
                y: q.y + d.1,
            })
            .collect()
    }

    fn seg_dist(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 == 0.0 {
            0.0
        } else {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
        };
        (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
    }

    /// The smallest gap between two rings (0 when they cross or one is inside the other).
    fn gap(a: &[Point], b: &[Point]) -> f64 {
        let pa: Vec<(f64, f64)> = a.iter().map(|p| (p.x, p.y)).collect();
        let pb: Vec<(f64, f64)> = b.iter().map(|p| (p.x, p.y)).collect();
        let inside = |q: (f64, f64), ring: &[(f64, f64)]| {
            let mut hit = false;
            for i in 0..ring.len() {
                let (x1, y1) = ring[i];
                let (x2, y2) = ring[(i + 1) % ring.len()];
                if (y1 > q.1) != (y2 > q.1) {
                    let x = x1 + (q.1 - y1) / (y2 - y1) * (x2 - x1);
                    if x > q.0 {
                        hit = !hit;
                    }
                }
            }
            hit
        };
        if pa.iter().any(|q| inside(*q, &pb)) || pb.iter().any(|q| inside(*q, &pa)) {
            return 0.0;
        }
        let mut best = f64::INFINITY;
        for i in 0..pa.len() {
            let (a0, a1) = (pa[i], pa[(i + 1) % pa.len()]);
            for j in 0..pb.len() {
                let (b0, b1) = (pb[j], pb[(j + 1) % pb.len()]);
                // segment to segment: the four endpoint distances are enough for two
                // polygons that do not cross
                best = best.min(seg_dist(a0, b0, b1));
                best = best.min(seg_dist(a1, b0, b1));
                best = best.min(seg_dist(b0, a0, a1));
                best = best.min(seg_dist(b1, a0, a1));
            }
        }
        best
    }

    #[test]
    fn two_pockets_closer_than_the_margin_are_pushed_to_the_margin() {
        let a = rect(42.0, 21.0, 40.0, 20.0);
        let b = rect(42.0, 31.0, 40.0, 20.0);
        let pockets = vec![a.clone(), b.clone()];
        let shifts = tool_margin_shifts(&pockets, 5.0, None).unwrap();
        let ga = gap(&shifted(&a, shifts[0]), &shifted(&b, shifts[1]));
        assert!(
            (ga - 5.0).abs() < 0.05,
            "the gap is the margin, not twice it: {ga} (shifts {:?})",
            shifts
        );
        // the earlier tool is the anchor and the later one gives way
        assert!(
            shifts[0].0.abs() < 1e-6 && shifts[0].1.abs() < 1e-6,
            "{:?}",
            shifts
        );
    }

    #[test]
    fn two_pockets_that_keep_the_margin_are_left_where_they_are() {
        let a = rect(42.0, 21.0, 40.0, 20.0);
        let b = rect(42.0, 46.0, 40.0, 20.0); // 5 mm apart
        let pockets = vec![a.clone(), b.clone()];
        let shifts = tool_margin_shifts(&pockets, 5.0, None).unwrap();
        for (dx, dy) in &shifts {
            assert!(dx.abs() < 1e-6 && dy.abs() < 1e-6, "{:?}", shifts);
        }
        assert!((gap(&shifted(&a, shifts[0]), &shifted(&b, shifts[1])) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn no_margin_still_forbids_overlapping_pockets() {
        let a = rect(42.0, 21.0, 40.0, 20.0);
        let b = rect(42.0, 31.0, 40.0, 20.0);
        let pockets = vec![a.clone(), b.clone()];
        let shifts = tool_margin_shifts(&pockets, 0.0, None).unwrap();
        let g = gap(&shifted(&a, shifts[0]), &shifted(&b, shifts[1]));
        assert!(g.abs() < 0.05, "touching is allowed at margin 0: {g}");
    }

    #[test]
    fn a_margin_footprint_is_pulled_inside_the_interior() {
        // interior 5..79 x 5..37: a 40 x 20 pocket centred at y 12 puts its footprint (grown
        // by 2.5) at y 0 .. 24.5, through the wall keep-out
        let a = rect(42.0, 12.0, 40.0, 20.0);
        let pockets = vec![a.clone()];
        let shifts = tool_margin_shifts(&pockets, 5.0, Some((5.0, 5.0, 79.0, 37.0))).unwrap();
        let p = &shifted(&a, shifts[0])[0];
        assert!((p.y - 7.5).abs() < 1e-6, "pulled to the keep-out: {p:?}");
    }

    #[test]
    fn three_pockets_all_keep_the_margin() {
        let pockets = vec![
            rect(42.0, 21.0, 40.0, 20.0),
            rect(42.0, 27.0, 40.0, 20.0),
            rect(50.0, 24.0, 20.0, 20.0),
        ];
        // room for all three: a 74 x 74 interior cannot hold them, this one can
        let shifts = tool_margin_shifts(&pockets, 5.0, Some((5.0, 5.0, 200.0, 200.0))).unwrap();
        for i in 0..pockets.len() {
            for j in (i + 1)..pockets.len() {
                let g = gap(
                    &shifted(&pockets[i], shifts[i]),
                    &shifted(&pockets[j], shifts[j]),
                );
                assert!(g >= 5.0 - 0.05, "pair {i},{j} gap {g}");
            }
        }
    }

    #[test]
    fn a_margin_ring_is_the_pocket_grown_by_half_the_margin() {
        let a = rect(42.0, 21.0, 40.0, 20.0);
        let ring = margin_ring(&a.points, 2.5).unwrap();
        let xs: Vec<f64> = ring.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = ring.iter().map(|p| p.y).collect();
        let (min_x, max_x) = (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        assert!(
            (max_x - min_x - 45.0).abs() < 1e-6,
            "width {}",
            max_x - min_x
        );
        assert!(
            (max_y - min_y - 25.0).abs() < 1e-6,
            "height {}",
            max_y - min_y
        );
    }
}

/// Move `cur` clear of `ring` while staying inside `bounds`: the line-of-centres move
/// `separate` gives, or — when that would leave the keep-out — the shortest of the four axis
/// moves that clears the ring's bounds. None when nothing inside `bounds` clears it.
fn nudge(
    ring: &CrossSection,
    cur: &CrossSection,
    bounds: (f64, f64, f64, f64),
) -> Option<(f64, f64)> {
    let (lo_x, lo_y, hi_x, hi_y) = bounds;
    let inside = |c: &CrossSection| {
        let b = c.bounds();
        b.min.x >= lo_x - 1e-9
            && b.max.x <= hi_x + 1e-9
            && b.min.y >= lo_y - 1e-9
            && b.max.y <= hi_y + 1e-9
    };
    if let Some((dx, dy)) = separate(ring, cur)
        && inside(&cur.translate(Vec2::new(dx, dy)))
    {
        return Some((dx, dy));
    }
    let rb = ring.bounds();
    let cb = cur.bounds();
    let cands = [
        (rb.min.x - cb.max.x, 0.0),
        (rb.max.x - cb.min.x, 0.0),
        (0.0, rb.min.y - cb.max.y),
        (0.0, rb.max.y - cb.min.y),
    ];
    let mut best: Option<(f64, f64, f64)> = None;
    for (dx, dy) in cands {
        let moved = cur.translate(Vec2::new(dx, dy));
        if !inside(&moved) || overlaps(ring, &moved) {
            continue;
        }
        let d = dx.abs() + dy.abs();
        if best.map(|b| d < b.2).unwrap_or(true) {
            best = Some((dx, dy, d));
        }
    }
    best.map(|(dx, dy, _)| (dx, dy))
}

/// The shifts that keep each label clear of every pocket's margin ring (the pockets are the
/// anchors, the label gives way — the same rule `tool_margin_shifts` applies between tools)
/// while each label's footprint box stays inside its own keep-out `bounds`. Uses the same
/// `separate` and `axis_push` moves. Returns None when they cannot be settled in 32 passes.
///
/// `boxes` are the footprint boxes (min_x, min_y, max_x, max_y); `bounds` are the allowed
/// boxes (lo_x, lo_y, hi_x, hi_y) each footprint must stay inside.
pub fn label_shifts(
    boxes: &[(f64, f64, f64, f64)],
    bounds: &[(f64, f64, f64, f64)],
    pockets: &[Pocket],
    padding: f64,
) -> Option<Vec<(f64, f64)>> {
    if boxes.is_empty() {
        return Some(Vec::new());
    }
    let half = padding.max(0.0) / 2.0;
    let rings: Vec<CrossSection> = pockets
        .iter()
        .map(|p| margin_footprint(&p.points, half))
        .collect::<Option<Vec<_>>>()?;
    let base: Vec<CrossSection> = boxes
        .iter()
        .map(|(x0, y0, x1, y1)| {
            CrossSection::new(vec![vec![
                Vec2::new(*x0, *y0),
                Vec2::new(*x1, *y0),
                Vec2::new(*x1, *y1),
                Vec2::new(*x0, *y1),
            ]])
        })
        .collect();
    let mut shifts = vec![(0.0_f64, 0.0_f64); base.len()];
    for _pass in 0..32 {
        let mut moved = false;
        for j in 0..base.len() {
            let cur = base[j].translate(Vec2::new(shifts[j].0, shifts[j].1));
            let b = cur.bounds();
            let (lo_x, lo_y, hi_x, hi_y) = bounds[j];
            let dx = axis_push(lo_x, hi_x, b.min.x, b.max.x);
            let dy = axis_push(lo_y, hi_y, b.min.y, b.max.y);
            if dx.abs() > 1e-9 || dy.abs() > 1e-9 {
                shifts[j].0 += dx;
                shifts[j].1 += dy;
                moved = true;
            }
            for ring in &rings {
                let cur = base[j].translate(Vec2::new(shifts[j].0, shifts[j].1));
                if !overlaps(ring, &cur) {
                    continue;
                }
                match nudge(ring, &cur, (lo_x, lo_y, hi_x, hi_y)) {
                    Some((dx, dy)) => {
                        shifts[j].0 += dx;
                        shifts[j].1 += dy;
                        moved = true;
                    }
                    None => return None,
                }
            }
        }
        if !moved {
            return Some(shifts);
        }
    }
    None
}

#[cfg(test)]
mod label_tests {
    use super::*;

    fn rect(cx: f64, cy: f64, w: f64, h: f64) -> Pocket {
        Pocket {
            points: vec![
                Point {
                    x: cx - w / 2.0,
                    y: cy - h / 2.0,
                },
                Point {
                    x: cx + w / 2.0,
                    y: cy - h / 2.0,
                },
                Point {
                    x: cx + w / 2.0,
                    y: cy + h / 2.0,
                },
                Point {
                    x: cx - w / 2.0,
                    y: cy + h / 2.0,
                },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: Vec::new(),
        }
    }

    #[test]
    fn a_label_is_pushed_out_of_a_pocket_margin() {
        let pockets = vec![rect(50.0, 50.0, 40.0, 40.0)];
        // label box 20 x 10 sitting on the pocket's centre; its keep-out is the 10..190 box
        let boxes = vec![(40.0, 45.0, 60.0, 55.0)];
        let bounds = vec![(10.0, 10.0, 190.0, 190.0)];
        let shifts = label_shifts(&boxes, &bounds, &pockets, 5.0).unwrap();
        let (dx, dy) = shifts[0];
        assert!(dx.abs() > 20.0 || dy.abs() > 20.0, "not pushed: {dx} {dy}");
        // the moved label no longer overlaps the pocket's margin ring
        let half = 2.5;
        let ring = margin_footprint(&pockets[0].points, half).unwrap();
        let moved = CrossSection::new(vec![vec![
            Vec2::new(boxes[0].0 + dx, boxes[0].1 + dy),
            Vec2::new(boxes[0].2 + dx, boxes[0].1 + dy),
            Vec2::new(boxes[0].2 + dx, boxes[0].3 + dy),
            Vec2::new(boxes[0].0 + dx, boxes[0].3 + dy),
        ]]);
        assert!(!overlaps(&ring, &moved));
    }

    #[test]
    fn a_label_that_cannot_keep_the_margin_gives_up() {
        // the pocket margin ring fills the whole keep-out: no place for the label
        let pockets = vec![rect(100.0, 100.0, 180.0, 180.0)];
        let boxes = vec![(40.0, 45.0, 60.0, 55.0)];
        let bounds = vec![(10.0, 10.0, 190.0, 190.0)];
        assert!(label_shifts(&boxes, &bounds, &pockets, 5.0).is_none());
    }
    #[test]
    fn a_label_pinned_to_the_wall_gives_way_along_the_other_axis() {
        let pockets = vec![rect(50.0, 50.0, 40.0, 40.0)];
        // the label grazes the margin ring at the left edge of its keep-out box
        let boxes = vec![(10.0, 45.0, 28.0, 55.0)];
        let bounds = vec![(10.0, 10.0, 90.0, 90.0)];
        let shifts = label_shifts(&boxes, &bounds, &pockets, 5.0).unwrap();
        let (dx, dy) = shifts[0];
        assert!(dx.abs() < 1e-9, "moved through the wall: dx {dx}");
        assert!(dy.abs() > 20.0, "not pushed along y: {dy}");
        let (x0, y0, x1, y1) = boxes[0];
        assert!(x0 + dx >= 10.0 - 1e-9 && x1 + dx <= 90.0 + 1e-9);
        assert!(y0 + dy >= 10.0 - 1e-9 && y1 + dy <= 90.0 + 1e-9);
    }
}
