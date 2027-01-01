//! Bin labels: text laid out from the bundled DejaVu Bold faces, as polygons the CSG kernel
//! extrudes (raised) or cuts (engraved) on the bin's top face.

use crate::spec::{Label, LabelFamily, LabelMode};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use ttf_parser::{Face, OutlineBuilder};

const SANS: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");
const SERIF: &[u8] = include_bytes!("../fonts/DejaVuSerif-Bold.ttf");

/// A glyph outline collected as closed rings in font units.
#[derive(Default)]
struct Glyph {
    rings: Vec<Vec<(f64, f64)>>,
    cur: Vec<(f64, f64)>,
}

impl Glyph {
    fn finish(&mut self) {
        if self.cur.len() > 2 {
            let first = self.cur[0];
            let last = *self.cur.last().unwrap();
            if (first.0 - last.0).abs() > 1e-9 || (first.1 - last.1).abs() > 1e-9 {
                self.cur.push(first);
            }
            self.rings.push(std::mem::take(&mut self.cur));
        } else {
            self.cur.clear();
        }
    }
}

impl OutlineBuilder for Glyph {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish();
        self.cur.push((x as f64, y as f64));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.cur.push((x as f64, y as f64));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let Some(&(x0, y0)) = self.cur.last() else {
            return;
        };
        let (x1, y1, x, y) = (x1 as f64, y1 as f64, x as f64, y as f64);
        for i in 1..=6 {
            let t = i as f64 / 6.0;
            let m = 1.0 - t;
            self.cur.push((
                m * m * x0 + 2.0 * m * t * x1 + t * t * x,
                m * m * y0 + 2.0 * m * t * y1 + t * t * y,
            ));
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let Some(&(x0, y0)) = self.cur.last() else {
            return;
        };
        let (x1, y1, x2, y2, x, y) = (
            x1 as f64, y1 as f64, x2 as f64, y2 as f64, x as f64, y as f64,
        );
        for i in 1..=8 {
            let t = i as f64 / 8.0;
            let m = 1.0 - t;
            self.cur.push((
                m * m * m * x0 + 3.0 * m * m * t * x1 + 3.0 * m * t * t * x2 + t * t * t * x,
                m * m * m * y0 + 3.0 * m * m * t * y1 + 3.0 * m * t * t * y2 + t * t * t * y,
            ));
        }
    }

    fn close(&mut self) {
        self.finish();
    }
}

fn face(family: LabelFamily) -> Option<Face<'static>> {
    let data: &'static [u8] = match family {
        LabelFamily::Sans => SANS,
        LabelFamily::Serif => SERIF,
    };
    Face::parse(data, 0).ok()
}

/// The label's text as closed rings in the bin layout frame (mm), centred on the label's
/// anchor and turned by its rotation. The first ring of a letter is its outer contour; the
/// inner contours (the counter of an `o`) ride along and the kernel's even-odd fill uses them.
pub fn label_rings(label: &Label, outer_w: f64, outer_h: f64) -> Vec<Vec<Vec2>> {
    let size = label.size_mm.max(0.5);
    let Some(face) = face(label.family) else {
        return Vec::new();
    };
    let upem = face.units_per_em() as f64;
    let scale = size / upem;
    let mut pen = 0.0_f64;
    let mut rings: Vec<Vec<(f64, f64)>> = Vec::new();
    for ch in label.text.chars() {
        let Some(gid) = face.glyph_index(ch) else {
            pen += size * 0.4;
            continue;
        };
        let mut g = Glyph::default();
        face.outline_glyph(gid, &mut g);
        g.finish();
        for ring in g.rings {
            rings.push(
                ring.into_iter()
                    .map(|(x, y)| (pen + x * scale, y * scale))
                    .collect(),
            );
        }
        let adv = face.glyph_hor_advance(gid).unwrap_or(0) as f64 * scale;
        pen += adv;
    }
    if rings.is_empty() {
        return Vec::new();
    }
    // TrueType outer contours wind clockwise; the kernel's fill rule wants the outer ring
    // positive, so flip every ring when the largest one comes out negative
    let mut biggest = 0.0_f64;
    let mut biggest_abs = 0.0_f64;
    for r in &rings {
        let mut a = 0.0;
        for i in 0..r.len() {
            let (x0, y0) = r[i];
            let (x1, y1) = r[(i + 1) % r.len()];
            a += x0 * y1 - x1 * y0;
        }
        if a.abs() > biggest_abs {
            biggest_abs = a.abs();
            biggest = a;
        }
    }
    if biggest < 0.0 {
        for r in &mut rings {
            r.reverse();
        }
    }
    // centre the text's bounding box on the anchor, then turn it about the anchor
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for r in &rings {
        for &(x, y) in r {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let rad = label.rotation_deg.to_radians();
    let (sin, cos) = (rad.sin(), rad.cos());
    rings
        .into_iter()
        .map(|r| {
            // the y flip of the layout -> solid mapping mirrors the winding back
            r.into_iter()
                .rev()
                .map(|(x, y)| {
                    let (dx, dy) = (x - cx, y - cy);
                    // the layout frame is origin top-left, y down; the solid is centred, y up
                    let lx = label.x_mm + dx * cos - dy * sin;
                    let ly = label.y_mm + dx * sin + dy * cos;
                    Vec2::new(lx - outer_w / 2.0, outer_h / 2.0 - ly)
                })
                .collect()
        })
        .collect()
}

/// The label's half-extents in the layout frame: the rotated text's bounding box, the same
/// quantity a channel's `half_extents` gives the keep-out rule.
pub fn label_extents(label: &Label, outer_w: f64, outer_h: f64) -> (f64, f64) {
    let rings = label_rings(label, outer_w, outer_h);
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for r in &rings {
        for p in r {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
    }
    if rings.is_empty() {
        return (0.0, 0.0);
    }
    ((max_x - min_x) / 2.0, (max_y - min_y) / 2.0)
}

/// The label's text extruded `depth` mm up from z = 0, or None when there is nothing to cut.
pub fn label_solid(rings: &[Vec<Vec2>], depth: f64) -> Option<Manifold> {
    if rings.is_empty() || depth <= 0.0 {
        return None;
    }
    let cs = CrossSection::new(rings.to_vec());
    if cs.area() <= 0.0 {
        return None;
    }
    Some(crate::shell::extrude(&cs.to_polygons(), depth))
}

/// The solid a label adds (raised) or cuts (engraved) at the bin's top face, `top_z`.
pub fn label_at(label: &Label, top_z: f64, outer_w: f64, outer_h: f64) -> Option<Manifold> {
    let rings = label_rings(label, outer_w, outer_h);
    let depth = label.depth_mm.clamp(0.0, 10.0);
    // a 0.05 mm overlap keeps the faces off coplanar contact; the visible size is the depth
    let overlap = 0.05;
    let (z, height) = match label.mode {
        LabelMode::Raised => (top_z - overlap, depth + overlap),
        LabelMode::Engraved => (top_z - depth + overlap, depth + overlap),
    };
    let solid = label_solid(&rings, height)?;
    Some(solid.translate(Vec3::new(0.0, 0.0, z)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::BinSpec;

    fn label(mode: LabelMode) -> Label {
        Label {
            text: "AB".into(),
            x_mm: 21.0,
            y_mm: 1.05,
            rotation_deg: 0.0,
            size_mm: 1.4,
            depth_mm: 1.0,
            family: LabelFamily::Sans,
            mode,
        }
    }

    #[test]
    fn a_label_lays_out_as_rings_with_an_area() {
        let rings = label_rings(&label(LabelMode::Raised), 41.5, 41.5);
        assert!(rings.len() >= 2, "rings {}", rings.len());
        let cs = CrossSection::new(rings);
        assert!(cs.area() > 0.5, "area {}", cs.area());
    }

    #[test]
    fn the_serif_face_lays_out_too() {
        let mut l = label(LabelMode::Raised);
        l.family = LabelFamily::Serif;
        let cs = CrossSection::new(label_rings(&l, 41.5, 41.5));
        assert!(cs.area() > 0.5, "area {}", cs.area());
    }

    #[test]
    fn an_engraved_label_cuts_and_a_raised_one_adds() {
        let base = BinSpec {
            grid_x: 1.0,
            grid_y: 1.0,
            height_units: 2.0,
            stacking_lip: false,
            ..BinSpec::default()
        };
        let plain = crate::build_bin(&base, &[]).unwrap().volume();
        let engraved = BinSpec {
            labels: vec![label(LabelMode::Engraved)],
            ..base.clone()
        };
        let raised = BinSpec {
            labels: vec![label(LabelMode::Raised)],
            ..base.clone()
        };
        let e = crate::build_bin(&engraved, &[]).unwrap().volume();
        let r = crate::build_bin(&raised, &[]).unwrap().volume();
        let area = CrossSection::new(label_rings(&label(LabelMode::Raised), 41.5, 41.5)).area();
        assert!(
            (plain - e - area * 1.0).abs() < area * 0.35,
            "engraved delta {} vs area {area}",
            plain - e
        );
        assert!(
            (r - plain - area * 1.0).abs() < area * 0.35,
            "raised delta {} vs area {area}",
            r - plain
        );
    }

    #[test]
    fn a_label_reports_its_half_extents_and_turns_them() {
        let l = label(LabelMode::Raised);
        let (hw, hh) = label_extents(&l, 41.5, 41.5);
        assert!(hw > hh && hw > 0.5 && hh > 0.3, "extents {hw} {hh}");
        let turned = Label {
            rotation_deg: 90.0,
            ..l.clone()
        };
        let (tw, th) = label_extents(&turned, 41.5, 41.5);
        assert!(
            (tw - hh).abs() < 0.05 && (th - hw).abs() < 0.05,
            "turned {tw} {th} vs {hw} {hh}"
        );
    }
    #[test]
    fn a_label_inside_the_interior_stands_on_the_wall_top() {
        let base = BinSpec {
            grid_x: 1.0,
            grid_y: 1.0,
            height_units: 2.0,
            stacking_lip: true,
            ..BinSpec::default()
        };
        let plain = crate::build_bin(&base, &[]).unwrap().volume();
        let l = Label {
            text: "AB".into(),
            x_mm: 21.0,
            y_mm: 21.0,
            rotation_deg: 0.0,
            size_mm: 1.4,
            depth_mm: 1.0,
            family: LabelFamily::Sans,
            mode: LabelMode::Raised,
        };
        let spec = BinSpec {
            labels: vec![l.clone()],
            ..base.clone()
        };
        let r = crate::build_bin(&spec, &[]).unwrap().volume();
        let area = CrossSection::new(label_rings(&l, 41.5, 41.5)).area();
        assert!(
            (r - plain - area * 1.0).abs() < area * 0.35,
            "raised delta {} vs area {area}",
            r - plain
        );
    }

    #[test]
    fn a_label_on_the_rim_of_a_lipped_bin_stands_on_the_lip_top() {
        let base = BinSpec {
            grid_x: 1.0,
            grid_y: 1.0,
            height_units: 2.0,
            stacking_lip: true,
            ..BinSpec::default()
        };
        let plain = crate::build_bin(&base, &[]).unwrap().volume();
        let l = Label {
            text: "AB".into(),
            x_mm: 21.0,
            y_mm: 1.05,
            rotation_deg: 0.0,
            size_mm: 1.4,
            depth_mm: 1.0,
            family: LabelFamily::Sans,
            mode: LabelMode::Raised,
        };
        let spec = BinSpec {
            labels: vec![l.clone()],
            ..base.clone()
        };
        let r = crate::build_bin(&spec, &[]).unwrap().volume();
        let area = CrossSection::new(label_rings(&l, 41.5, 41.5)).area();
        assert!(
            (r - plain - area * 1.0).abs() < area * 0.35,
            "lip-top delta {} vs area {area}",
            r - plain
        );
    }
}
