//! Solid modelling: the Gridfinity bin shell, its stacking lip, magnet holes and the cut
//! pockets, as manifolds. The rules (pocket depth, depth bands) come from `sporvaerk-core`;
//! this crate turns a bin spec and a list of pockets into a watertight solid and an STL.

use manifold_rust::linalg::Vec3;
use manifold_rust::manifold::Manifold;
use sporvaerk_core::Point;
use stl::Watertight;

pub mod bridge;
pub mod chamfer;
pub mod cuts;
pub mod margin;
pub mod nest;
pub mod pocket;
pub mod shell;
pub mod smooth;
pub mod spec;
pub mod stl;
pub mod text;

pub use bridge::{ToolPocket, ToolProfile, placed_pocket, pocket_for_tool};
pub use chamfer::{effective_chamfer, pocket_chamfer};
pub use cuts::{cut_cutter, make_cuts, resolve_depth};
pub use margin::{margin_ring, tool_margin_shifts};
pub use nest::{NestLayout, NestResult, NestTool, nest_placed_tools};
pub use smooth::{prepare_outline, simplify_outline, smooth_ring};
pub use spec::{BinSpec, DepthProfile, Pocket, ProfileStation};
pub use stl::StlError;

/// A built bin: the manifold plus what the caller needs to report it.
pub struct Bin {
    solid: Manifold,
}

#[derive(Debug, thiserror::Error)]
pub enum GeomError {
    #[error("the solid is not a valid manifold: {0:?}")]
    NotManifold(String),
    #[error("stl: {0}")]
    Stl(#[from] StlError),
}

impl Bin {
    /// The solid's volume in mm³.
    pub fn volume(&self) -> f64 {
        self.solid.volume()
    }

    /// Triangle count of the exported mesh.
    pub fn num_tri(&self) -> usize {
        self.solid.num_tri()
    }

    /// Axis-aligned bounds `[min_x, min_y, min_z, max_x, max_y, max_z]` in mm.
    pub fn bounds(&self) -> [f64; 6] {
        let b = self.solid.bounding_box();
        [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z]
    }

    /// The manifold status: `NoError` for a valid solid.
    pub fn status(&self) -> String {
        format!("{:?}", self.solid.status())
    }

    /// Whether the mesh is closed: every undirected edge is shared by exactly two triangles.
    pub fn is_watertight(&self) -> bool {
        self.solid.get_mesh_gl64(-1).is_watertight()
    }

    /// The solid as a binary STL.
    pub fn stl(&self) -> Result<Vec<u8>, StlError> {
        stl::binary_stl(&self.solid)
    }

    /// The solid as a binary STL plus whether its mesh is closed, from one mesh extraction:
    /// the STL routes need both and used to extract twice.
    pub fn export(&self) -> Result<(Vec<u8>, bool), StlError> {
        stl::binary_stl_with_watertight(&self.solid)
    }
}

/// True when no two parts' bounding boxes overlap — the only case where `Manifold::compose`
/// is safe. The check is conservative (it allows a false "not disjoint"), which costs a
/// boolean and never a bad solid.
fn pairwise_disjoint(parts: &[Manifold]) -> bool {
    let boxes: Vec<_> = parts.iter().map(|p| p.bounding_box()).collect();
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let (a, b) = (&boxes[i], &boxes[j]);
            let overlap = a.min.x <= b.max.x
                && a.max.x >= b.min.x
                && a.min.y <= b.max.y
                && a.max.y >= b.min.y
                && a.min.z <= b.max.z
                && a.max.z >= b.min.z;
            if overlap {
                return false;
            }
        }
    }
    true
}

/// Build the bin: shell, lip, magnets, then every pocket subtracted in one pass.
///
/// Pockets are in the bin's layout frame (millimetres from the bin's top-left corner), the
/// same frame the API and the UI use; `Pocket::to_manifold_frame` converts to the centred,
/// y-up frame the solid is modelled in.
/// The deepest pocket a bin of `height_units` may take: the wall top less the base floor and
/// a 2 mm margin. `build_bin` clamps every pocket and cut depth to it, and the API reports it
/// in `x-sporvaerk-max-depth-mm` so a slider's ceiling is the generator's own number.
pub fn max_pocket_depth(height_units: f64) -> f64 {
    height_units * shell::GF_HEIGHT_UNIT - shell::GF_BASE_HEIGHT - 2.0
}

pub fn build_bin(spec: &BinSpec, pockets: &[Pocket]) -> Result<Bin, GeomError> {
    let outer_w = spec.grid_x * shell::GF_GRID - 0.5;
    let outer_h = spec.grid_y * shell::GF_GRID - 0.5;
    let wall_top_z = spec.height_units * shell::GF_HEIGHT_UNIT;

    let mut body = shell::build_shell_with_lip(spec);

    // The magnet holes are already drilled into the shell (one drilled base unit,
    // cloned per full cell — see shell::base_deck_magnets), so they are not a cutter here.
    let mut cutters: Vec<Manifold> = Vec::new();

    let max_depth = max_pocket_depth(spec.height_units);
    for p in pockets {
        if let Some(c) = pocket::pocket_cutter(p, spec, wall_top_z, max_depth, outer_w, outer_h) {
            cutters.push(c);
        }
    }

    // finger holes: cut on the pocket that carries them, at their own depth else the
    // placement's else the bin's cutout depth. They share the pocket's frame: a hole at
    // (x, y) of a pocket outline is at the same layout (x, y).
    let to_solid = |p: Point| layout_to_solid(p, outer_w, outer_h);
    let clip = pocket::interior_rect(spec);
    let clip_cut = |c| chamfer::clip_to_interior(c, &clip, wall_top_z, max_depth);
    // Tool holes can use the layout margin up to the wall/lip inset.
    let wall_clip = pocket::interior_rect(&BinSpec {
        margin_mm: 0.0,
        ..spec.clone()
    });
    let clip_tool_cut = |c| chamfer::clip_to_interior(c, &wall_clip, wall_top_z, max_depth);
    for p in pockets {
        if p.finger_holes.is_empty() {
            continue;
        }
        // the hole coordinates are relative to the pocket's own placement: the pocket outline
        // is already in the layout frame, and so are the holes
        if let Some(c) = cuts::make_cuts(
            &p.finger_holes,
            wall_top_z,
            max_depth,
            spec.cutout_depth,
            p.depth_override,
            &to_solid,
        ) && let Some(clipped) = clip_tool_cut(c)
        {
            cutters.push(clipped);
        }
    }

    // finger channels: bin-level scoops that join several pockets. They belong to the bin,
    // not to a tool, so they cut whether or not the bin holds tools, at the bin's cutout
    // depth (or their own override), and are clipped to the interior so they never breach
    // the wall.
    if let Some(c) = cuts::make_cuts(
        &spec.channels,
        wall_top_z,
        max_depth,
        spec.cutout_depth,
        None,
        &to_solid,
    ) && let Some(clipped) = clip_cut(c)
    {
        cutters.push(clipped);
    }

    // top-edge chamfers: a tapered bevel around every pocket and finger hole. The bevel's
    // floor is the pocket's own depth, or its shallowest point when it is profiled.
    if spec.cutout_chamfer > 0.0 {
        for p in pockets {
            let floor_depth = match pocket::profile_floor(p, spec, max_depth, outer_w, outer_h) {
                Some(floor) => floor.shallowest(),
                None => sporvaerk_core::resolve_pocket_depth(
                    p.depth_override,
                    None,
                    spec.cutout_depth,
                    max_depth,
                ),
            };
            if let Some(c) = chamfer::pocket_chamfer(
                p,
                spec,
                spec.cutout_chamfer,
                floor_depth,
                wall_top_z,
                outer_w,
                outer_h,
            ) && let Some(clipped) = clip_cut(c)
            {
                cutters.push(clipped);
            }
            if let Some(c) = cuts::make_cut_chamfers(
                &p.finger_holes,
                p.depth_override,
                spec.cutout_depth,
                spec.cutout_chamfer,
                max_depth,
                wall_top_z,
                &to_solid,
            ) && let Some(clipped) = clip_tool_cut(c)
            {
                cutters.push(clipped);
            }
        }
        // a channel's top edge is bevelled like the finger holes around it
        cutters.extend(
            cuts::make_cut_chamfers(
                &spec.channels,
                None,
                spec.cutout_depth,
                spec.cutout_chamfer,
                max_depth,
                wall_top_z,
                &to_solid,
            )
            .and_then(clip_cut),
        );
    }

    if !cutters.is_empty() {
        // Compose when every cutter is disjoint from the others (magnets never touch a pocket
        // cutter); a boolean only when some two overlap (a bevel against its pocket). Composing
        // a pair that shares a face gives a non-manifold result, so the disjointness is checked
        // rather than assumed.
        let all = if pairwise_disjoint(&cutters) {
            Manifold::compose(&cutters)
        } else {
            Manifold::batch_boolean(&cutters, manifold_rust::types::OpType::Add)
        };
        body = body.difference(&all);
    }

    // labels go on last, so each one stands on what the cuts leave under it
    // the bin's real top: the stacking lip rises above the wall when it is present
    let label_top_z = if spec.stacking_lip {
        wall_top_z + shell::LIP_D0 + shell::LIP_D1 + shell::LIP_D2
    } else {
        wall_top_z
    };
    let (ix0, iy0, ix1, iy1) = interior_layout_rect(spec);
    for label in &spec.labels {
        if label.text.trim().is_empty() {
            continue;
        }
        let (x, y) = (label.x_mm, label.y_mm);
        // inside the walls the bin is solid except where it is cut, so read the height left
        // under the anchor: the wall top, or the floor of a pocket
        let surface = if x > ix0 && x < ix1 && y > iy0 && y < iy1 {
            let at = layout_to_solid(Point { x, y }, outer_w, outer_h);
            let column =
                Manifold::cylinder(wall_top_z, 0.1, 0.1, 8).translate(Vec3::new(at.x, at.y, 0.0));
            body.intersection(&column).bounding_box().max.z
        } else {
            label_top_z
        };
        if let Some(solid) = crate::text::label_at(label, surface, outer_w, outer_h) {
            body = match label.mode {
                crate::spec::LabelMode::Raised => body.union(&solid),
                crate::spec::LabelMode::Engraved => body.difference(&solid),
            };
        }
    }

    let solid = body.translate(Vec3::new(0.0, 0.0, 0.0));
    match format!("{:?}", solid.status()).as_str() {
        "NoError" => Ok(Bin { solid }),
        other => Err(GeomError::NotManifold(other.to_string())),
    }
}

/// Convert a layout-frame point (origin top-left, y down) to the solid's frame (centred, y up).
/// The bin interior in the layout frame (millimetres from the bin's top-left, y down): the
/// rectangle every pocket, channel and finger hole is clipped to. `layout_to_solid` places the
/// layout origin 0.25 mm outside the solid, so the interior starts 0.25 mm in from each edge.
pub fn interior_layout_rect(spec: &BinSpec) -> (f64, f64, f64, f64) {
    let outer_w = spec.grid_x * shell::GF_GRID - 0.5;
    let outer_h = spec.grid_y * shell::GF_GRID - 0.5;
    let inset =
        sporvaerk_core::interior_inset(spec.wall_thickness, spec.stacking_lip, spec.margin_mm);
    (
        inset + 0.25,
        inset + 0.25,
        outer_w - inset + 0.25,
        outer_h - inset + 0.25,
    )
}

pub fn layout_to_solid(p: Point, outer_w: f64, outer_h: f64) -> Point {
    Point {
        x: p.x - outer_w / 2.0 - 0.25,
        y: -(p.y - outer_h / 2.0 - 0.25),
    }
}

/// The pocket's cross-section as the cut makes it — grown by the fit clearance and clipped
/// to the bin interior — as rings in the layout frame (mm from the bin's top-left, y down):
/// the outer ring and any holes. None when nothing of the pocket survives the clip.
pub fn pocket_rings(p: &Pocket, spec: &BinSpec) -> Option<(Vec<Point>, Vec<Vec<Point>>)> {
    let outer_w = spec.grid_x * shell::GF_GRID - 0.5;
    let outer_h = spec.grid_y * shell::GF_GRID - 0.5;
    let clip = pocket::interior_rect(spec);
    let cs = pocket::pocket_section(p, outer_w, outer_h, &clip)?;
    let polys = cs.to_polygons();
    let mut it = polys.into_iter();
    let outer = it.next()?;
    let back = |v: &manifold_rust::linalg::Vec2| Point {
        x: v.x + outer_w / 2.0 + 0.25,
        y: -v.y + outer_h / 2.0 + 0.25,
    };
    let outer_pts: Vec<Point> = outer.iter().map(back).collect();
    if outer_pts.len() < 3 {
        return None;
    }
    let holes: Vec<Vec<Point>> = it
        .filter(|h| h.len() >= 3)
        .map(|h| h.iter().map(back).collect())
        .collect();
    Some((outer_pts, holes))
}

/// Property tests. The geometry is specified on its own terms: a cut removes exactly its own
/// prism (or the inscribed mesh of its own curve, within the tessellation tolerance), every
/// solid is watertight, and every clamp holds. No test names an old implementation as the
/// authority, and no constant exists for the sake of one.
#[cfg(test)]
mod tests {
    use super::*;
    use sporvaerk_core::Point;

    fn rect_pocket(cx: f64, cy: f64, w: f64, h: f64) -> Pocket {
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
            holes: vec![],
            depth_override: None,
            profile: None,
            finger_holes: vec![],
        }
    }

    fn spec_2x1() -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        }
    }

    fn assert_close(actual: f64, expected: f64, tol: f64, what: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{what}: got {actual:.6}, expected {expected:.6} (tol {tol})"
        );
    }

    #[test]
    fn the_shell_is_a_closed_solid_of_the_right_extent() {
        let bin = build_bin(&spec_2x1(), &[]).unwrap();
        assert_eq!(bin.status(), "NoError");
        assert!(bin.is_watertight(), "the shell is watertight");
        let b = bin.bounds();
        assert_close(b[0], -41.75, 1e-6, "min x");
        assert_close(b[3], 41.75, 1e-6, "max x");
        assert_close(b[4], 20.75, 1e-6, "max y");
        assert_close(b[5], 28.0, 1e-6, "max z");
        assert!(bin.volume() > 0.0);
    }

    #[test]
    fn the_interior_rect_in_the_layout_frame_is_the_clip_rect() {
        // a 2 x 1 bin, wall 1.6, no lip, no margin: the solid is 83.5 x 41.5 centred on the
        // layout frame, so the interior starts 1.6 + 0.25 in from each layout edge
        let (lo_x, lo_y, hi_x, hi_y) = interior_layout_rect(&spec_2x1());
        assert_close(lo_x, 1.85, 1e-9, "min x");
        assert_close(lo_y, 1.85, 1e-9, "min y");
        assert_close(hi_x, 82.15, 1e-9, "max x");
        assert_close(hi_y, 40.15, 1e-9, "max y");
        // a 5 mm margin pulls it 5 mm further in on every side
        let m = interior_layout_rect(&BinSpec {
            margin_mm: 5.0,
            ..spec_2x1()
        });
        assert_close(m.0, 5.25, 1e-9, "margin min x");
        assert_close(m.1, 5.25, 1e-9, "margin min y");
        assert_close(m.2, 78.75, 1e-9, "margin max x");
        assert_close(m.3, 36.75, 1e-9, "margin max y");
    }

    #[test]
    fn a_pocket_clipped_at_the_margin_removes_exactly_the_clipped_area() {
        // a 76 x 30 pocket centred in a 2 x 1 bin, 20 mm deep, at margin 5: the interior spans
        // x 5.25..78.75 (73.5 mm) and the pocket y 6..36 (30 mm), so the cut removes
        // 73.5 * 30 * 20 mm3 — the drawn clip and the cut are the same polygon
        let spec = BinSpec {
            margin_mm: 5.0,
            ..spec_2x1()
        };
        let pocket = rect_pocket(42.0, 21.0, 76.0, 30.0);
        let plain = build_bin(&spec, &[]).unwrap();
        let cut = build_bin(&spec, std::slice::from_ref(&pocket)).unwrap();
        assert!(cut.is_watertight());
        assert_close(
            plain.volume() - cut.volume(),
            73.5 * 30.0 * 20.0,
            1.0,
            "clipped pocket volume",
        );
    }

    #[test]
    fn the_outer_margin_clips_a_pocket_further_from_the_wall() {
        // a pocket that spans the whole 2x1 bin: with no margin the wall rule (1.6 mm) is the
        // clip, with a 5 mm margin the clip sits 5 mm in, so less material is removed
        let pocket = rect_pocket(42.0, 21.0, 76.0, 30.0);
        let plain = build_bin(&spec_2x1(), std::slice::from_ref(&pocket)).unwrap();
        let margined = build_bin(
            &BinSpec {
                margin_mm: 5.0,
                ..spec_2x1()
            },
            &[pocket],
        )
        .unwrap();
        assert!(plain.is_watertight(), "plain watertight");
        assert!(margined.is_watertight(), "margined watertight");
        assert!(
            margined.volume() > plain.volume(),
            "the margin keeps material at the wall: {} vs {}",
            margined.volume(),
            plain.volume()
        );
    }

    #[test]
    fn the_lip_and_magnets_add_material_and_raise_the_top() {
        let plain = build_bin(&spec_2x1(), &[]).unwrap();
        let spec = BinSpec {
            magnets: true,
            stacking_lip: true,
            ..spec_2x1()
        };
        let dressed = build_bin(&spec, &[]).unwrap();
        // the lip raises the top by its profile height (LIP_D0 + LIP_D1 + LIP_D2 = 4.4 mm)
        assert_close(dressed.bounds()[5], 32.4, 1e-6, "lip top z");
        // magnets are drilled from the base and the lip adds a rim above the wall top
        assert!(dressed.volume() > 0.0);
        assert!(dressed.is_watertight());
        let with_magnets_only = build_bin(
            &BinSpec {
                magnets: true,
                stacking_lip: false,
                ..spec_2x1()
            },
            &[],
        )
        .unwrap();
        assert!(
            with_magnets_only.volume() < plain.volume(),
            "magnets remove material"
        );
    }

    #[test]
    fn a_flat_pocket_removes_exactly_its_prism() {
        let bin = build_bin(&spec_2x1(), &[rect_pocket(42.0, 21.0, 40.0, 20.0)]).unwrap();
        let shell = build_bin(&spec_2x1(), &[]).unwrap();
        assert_close(
            shell.volume() - bin.volume(),
            40.0 * 20.0 * 20.0,
            1e-6,
            "flat pocket cut",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_chamfer_beside_the_wall_is_clipped_to_the_interior() {
        // a pocket filling the whole interior has no room for a bevel on any side
        let pocket = [rect_pocket(42.0, 21.0, 100.0, 60.0)];
        let flat = build_bin(&spec_2x1(), &pocket).unwrap();
        let spec = BinSpec {
            cutout_chamfer: 4.0,
            ..spec_2x1()
        };
        let bevelled = build_bin(&spec, &pocket).unwrap();
        assert_close(bevelled.volume(), flat.volume(), 1e-6, "clipped bevel");
    }

    #[test]
    fn a_depth_override_cuts_to_that_depth() {
        let spec = spec_2x1();
        let shell = build_bin(&spec, &[]).unwrap();
        for depth in [20.0, 10.0, 5.0] {
            let mut pocket = rect_pocket(42.0, 21.0, 40.0, 20.0);
            pocket.depth_override = Some(depth);
            let bin = build_bin(&spec, &[pocket]).unwrap();
            assert_close(
                shell.volume() - bin.volume(),
                40.0 * 20.0 * depth,
                1e-6,
                "override cut",
            );
            assert!(bin.is_watertight());
        }
    }

    #[test]
    fn a_profiled_pocket_cuts_to_the_mean_of_its_stations() {
        let spec = spec_2x1();
        let shell = build_bin(&spec, &[]).unwrap();
        let mut pocket = rect_pocket(42.0, 21.0, 40.0, 20.0);
        pocket.profile = Some(DepthProfile {
            axis_deg: 0.0,
            t_max: 20.0,
            step_mm: 0.1,
            stations: vec![
                ProfileStation {
                    f: 0.45,
                    thickness_mm: 20.0,
                },
                ProfileStation {
                    f: 0.55,
                    thickness_mm: 8.0,
                },
            ],
            cross: Vec::new(),
            length: Vec::new(),
            width: Vec::new(),
            fillet: 0.0,
        });
        let bin = build_bin(&spec, &[pocket]).unwrap();
        // depth(u) = (t_max + t(u)) / 2 runs 20 -> 14, mean 17 mm over a 40 x 20 outline
        assert_close(
            shell.volume() - bin.volume(),
            40.0 * 20.0 * 17.0,
            0.05,
            "profiled cut",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn hand_tuned_sections_shape_the_floor_with_sharp_and_smooth_joins() {
        let knot = |at, rise, sharp| sporvaerk_core::Knot { at, rise, sharp };
        let removed = |sharp: bool| {
            let mut pocket = rect_pocket(42.0, 42.0, 40.0, 20.0);
            pocket.profile = Some(DepthProfile {
                axis_deg: 0.0,
                t_max: 20.0,
                step_mm: 0.1,
                stations: vec![ProfileStation {
                    f: 0.0,
                    thickness_mm: 20.0,
                }],
                cross: Vec::new(),
                length: vec![
                    knot(0.0, 0.0, sharp),
                    knot(0.4, 0.0, sharp),
                    knot(0.6, 6.0, sharp),
                    knot(1.0, 6.0, sharp),
                ],
                width: Vec::new(),
                fillet: 0.0,
            });
            let spec = BinSpec {
                grid_x: 2.0,
                grid_y: 2.0,
                height_units: 4.0,
                magnets: false,
                stacking_lip: false,
                ..Default::default()
            };
            let cut = pocket::pocket_cutter(&pocket, &spec, 28.0, 25.0, 83.5, 83.5).unwrap();
            assert!(cut.get_mesh_gl64(-1).is_watertight());
            cut.volume()
        };
        // a ramp over the middle fifth, then 6 mm up over the last two fifths
        let want = 40.0 * 20.0 * 20.0 - 20.0 * 6.0 * (4.0 + 16.0);
        assert_close(removed(true), want, 40.0, "creased");
        assert_close(removed(false), want, 40.0, "rounded");
    }

    #[test]
    fn a_tall_profile_keeps_its_shape_below_the_cut_depth_and_curves_across() {
        let spec = spec_2x1();
        let shell = build_bin(&spec, &[]).unwrap();
        let station = |f, thickness_mm| ProfileStation { f, thickness_mm };
        let removed = |cross: Vec<f64>| {
            let mut pocket = rect_pocket(42.0, 21.0, 40.0, 20.0);
            // depths 40 and 34, twice as deep as the 20 mm cut
            pocket.profile = Some(DepthProfile {
                axis_deg: 0.0,
                t_max: 40.0,
                step_mm: 0.1,
                stations: vec![station(0.45, 40.0), station(0.55, 28.0)],
                cross,
                length: Vec::new(),
                width: Vec::new(),
                fillet: 0.0,
            });
            let bin = build_bin(&spec, &[pocket]).unwrap();
            assert!(bin.is_watertight());
            shell.volume() - bin.volume()
        };
        // the 6 mm step survives the cap: half at 20, half at 14
        assert_close(removed(Vec::new()), 40.0 * 20.0 * 17.0, 0.05, "shifted");
        // the outer eighths rise by 0.2 of the 20 mm width and ease down to the flat middle:
        // 2 mm on average, to the mesh's fineness
        assert_close(
            removed(vec![0.2, 0.0, 0.0, 0.2]),
            40.0 * 20.0 * 15.0,
            10.0,
            "curved across",
        );
    }

    #[test]
    fn the_binary_stl_is_well_formed_and_closed() {
        let spec = BinSpec {
            grid_x: 1.0,
            grid_y: 1.0,
            height_units: 3.0,
            magnets: false,
            stacking_lip: false,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[]).unwrap();
        let bytes = bin.stl().unwrap();
        assert!(bytes.len() > 84);
        let tri_count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        assert_eq!(tri_count, bin.num_tri());
        assert_eq!(bytes.len(), 84 + tri_count * 50, "binary STL size");
        assert_eq!(&bytes[..9], b"sporvaerk", "header names the writer");
    }

    #[test]
    fn a_dressed_bin_is_unchanged_by_composition() {
        // The equality this opt must preserve: composing disjoint parts is the same solid,
        // not merely a similar one. Numbers from the unioned build on this host.
        let spec = BinSpec {
            grid_x: 3.0,
            grid_y: 5.0,
            height_units: 4.0,
            magnets: true,
            stacking_lip: true,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[]).unwrap();
        assert_eq!(bin.status(), "NoError");
        assert!(bin.is_watertight());
        assert_close(bin.volume(), 713336.5848, 1e-3, "dressed bin volume");
        assert_eq!(bin.num_tri(), 17004);

        // The magnet cutter alone: composed equals unioned, triangle for triangle.
        let composed = crate::shell::magnet_cutter_composed(&spec);
        let unioned = crate::shell::make_magnet_holes(&spec);
        assert_eq!(composed.num_tri(), unioned.num_tri());
        assert_close(composed.volume(), unioned.volume(), 1e-6, "cutter volume");

        // The shell alone: the composed deck plus the wall equals the unioned shell.
        let shell_composed = crate::shell::build_shell(&spec);
        let height = spec.height_units * crate::shell::GF_HEIGHT_UNIT;
        assert_close(
            shell_composed.bounding_box().max.z,
            height,
            1e-6,
            "shell top",
        );
        assert!(shell_composed.get_mesh_gl64(-1).is_watertight());
    }

    #[test]
    fn the_base_deck_is_the_same_solid_either_way() {
        // 3x5 full cells: the memoised deck must equal a deck built fresh per cell.
        use crate::shell::{GF_GRID, base_cell_layout, base_deck};
        let spec = BinSpec {
            grid_x: 3.0,
            grid_y: 5.0,
            height_units: 4.0,
            magnets: true,
            stacking_lip: true,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let x = base_cell_layout(spec.grid_x, GF_GRID);
        let y = base_cell_layout(spec.grid_y, GF_GRID);
        let memo = base_deck(&x, &y);
        let mut fresh = Vec::new();
        for (cy, ch) in &y {
            for (cx, cw) in &x {
                fresh.push(
                    crate::shell::base_unit(cw - 0.5, ch - 0.5).translate(Vec3::new(*cx, *cy, 0.0)),
                );
            }
        }
        let reference = Manifold::compose(&fresh);
        assert_eq!(memo.num_tri(), reference.num_tri(), "deck triangles");
        assert_close(memo.volume(), reference.volume(), 1e-6, "deck volume");
    }

    /// The numbers this opt must preserve: a 3x5x4 dressed bin, and the drilled deck vs the
    /// global cutter (the oracle) — same volume to 1e-6, same triangle count, watertight.
    #[test]
    fn the_base_deck_with_magnets_equals_the_global_cut() {
        use crate::shell::{GF_GRID, base_cell_layout, base_deck, base_deck_magnets};
        let spec = BinSpec {
            grid_x: 3.0,
            grid_y: 5.0,
            height_units: 4.0,
            magnets: true,
            stacking_lip: true,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let x = base_cell_layout(spec.grid_x, GF_GRID);
        let y = base_cell_layout(spec.grid_y, GF_GRID);
        let drilled = base_deck_magnets(&x, &y, &spec);
        let oracle = base_deck(&x, &y).difference(&crate::shell::magnet_cutter_composed(&spec));
        assert_eq!(
            drilled.num_tri(),
            oracle.num_tri(),
            "drilled deck triangles"
        );
        assert_close(
            drilled.volume(),
            oracle.volume(),
            1e-6,
            "drilled deck volume",
        );
        assert!(
            drilled.get_mesh_gl64(-1).is_watertight(),
            "drilled deck watertight"
        );
    }

    /// r59: uniting the lip with the small wall first and then onto the deck must give the
    /// same solid as the current order (deck ∪ wall, then the lip ring). The old path is the
    /// oracle: same triangle count, same volume to 1e-6, watertight, zero symmetric difference.
    #[test]
    fn the_lip_united_with_the_wall_first_is_the_same_solid() {
        use crate::shell::{GF_GRID, base_cell_layout, base_deck_magnets};
        let spec = BinSpec {
            grid_x: 3.0,
            grid_y: 5.0,
            height_units: 4.0,
            magnets: true,
            stacking_lip: true,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let height = spec.height_units * crate::shell::GF_HEIGHT_UNIT;
        let outer_w = spec.grid_x * GF_GRID - 0.5;
        let outer_h = spec.grid_y * GF_GRID - 0.5;
        let x = base_cell_layout(spec.grid_x, GF_GRID);
        let y = base_cell_layout(spec.grid_y, GF_GRID);

        // old order: deck ∪ wall, then add_lip_features
        let deck = base_deck_magnets(&x, &y, &spec);
        let wall = crate::shell::extrude(
            &crate::shell::rounded_rect(outer_w, outer_h, crate::shell::GF_CORNER_R),
            height - crate::shell::GF_BASE_HEIGHT,
        )
        .translate(Vec3::new(0.0, 0.0, crate::shell::GF_BASE_HEIGHT));
        let oracle =
            crate::shell::add_lip_features(deck.union(&wall), &spec, outer_w, outer_h, height);

        // new order: wall ∪ lip ring, then ∪ deck
        let lhs = crate::shell::build_shell_with_lip(&spec);

        assert_eq!(lhs.num_tri(), oracle.num_tri(), "shell triangle count");
        assert_close(lhs.volume(), oracle.volume(), 1e-6, "shell volume");
        assert!(lhs.get_mesh_gl64(-1).is_watertight(), "shell watertight");
        // the solid is the same, not merely similar: neither side has any volume the other lacks
        assert_eq!(lhs.difference(&oracle).num_tri(), 0, "lhs−oracle empty");
        assert_eq!(oracle.difference(&lhs).num_tri(), 0, "oracle−lhs empty");
    }

    #[test]
    fn export_extracts_the_mesh_once_and_agrees_with_both_readers() {
        let spec = BinSpec {
            grid_x: 3.0,
            grid_y: 5.0,
            height_units: 4.0,
            magnets: true,
            stacking_lip: true,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[]).unwrap();
        let (bytes, wet) = bin.export().unwrap();
        // the same answers as the two single-purpose readers
        assert_eq!(bytes, bin.stl().unwrap(), "export bytes differ from stl()");
        assert_eq!(
            wet,
            bin.is_watertight(),
            "export watertight differs from is_watertight()"
        );
        // and the STL is well formed
        let n = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        assert_eq!(bytes.len(), 84 + 50 * n);
        assert_eq!(n, bin.num_tri());
        assert!(wet);
    }
}

#[cfg(test)]
mod bridge_tests {
    use super::*;
    use sporvaerk_core::ThicknessStation;

    fn rect(w: f64, h: f64) -> Vec<sporvaerk_core::Point> {
        vec![
            sporvaerk_core::Point {
                x: -w / 2.0,
                y: -h / 2.0,
            },
            sporvaerk_core::Point {
                x: w / 2.0,
                y: -h / 2.0,
            },
            sporvaerk_core::Point {
                x: w / 2.0,
                y: h / 2.0,
            },
            sporvaerk_core::Point {
                x: -w / 2.0,
                y: h / 2.0,
            },
        ]
    }

    fn assert_close(actual: f64, expected: f64, tol: f64, what: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{what}: got {actual:.6}, expected {expected:.6} (tol {tol})"
        );
    }

    fn rect_pocket(cx: f64, cy: f64, w: f64, h: f64) -> Pocket {
        Pocket {
            points: vec![
                sporvaerk_core::Point {
                    x: cx - w / 2.0,
                    y: cy - h / 2.0,
                },
                sporvaerk_core::Point {
                    x: cx + w / 2.0,
                    y: cy - h / 2.0,
                },
                sporvaerk_core::Point {
                    x: cx + w / 2.0,
                    y: cy + h / 2.0,
                },
                sporvaerk_core::Point {
                    x: cx - w / 2.0,
                    y: cy + h / 2.0,
                },
            ],
            holes: vec![],
            depth_override: None,
            profile: None,
            finger_holes: vec![],
        }
    }

    fn tool<'a>(outline: &'a [sporvaerk_core::Point], clearance: f64) -> ToolPocket<'a> {
        ToolPocket {
            outline,
            holes: &[],
            clearance,
            depth_override: None,
            profile: None,
            finger_holes: &[],
            smoothed: false,
            smooth_level: 0.5,
        }
    }

    fn spec_2x1() -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        }
    }

    #[test]
    fn a_tool_outline_centred_in_the_bin_grows_by_its_clearance() {
        let outline = rect(40.0, 20.0);
        let t = tool(&outline, 1.0);
        let pocket = pocket_for_tool(&t, 2.0, 1.0).unwrap();
        assert_eq!(pocket.points.len(), 4);
        let xs: Vec<f64> = pocket.points.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = pocket.points.iter().map(|p| p.y).collect();
        let (min_x, max_x) = (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        // centred in 84 x 42 at (42, 21), grown by 1 mm each side: 42 x 22
        assert!((min_x - 21.0).abs() < 1e-6, "min x {min_x}");
        assert!((max_x - 63.0).abs() < 1e-6, "max x {max_x}");
        assert!((min_y - 10.0).abs() < 1e-6, "min y {min_y}");
        assert!((max_y - 32.0).abs() < 1e-6, "max y {max_y}");
    }

    #[test]
    fn the_ring_a_pocket_reports_is_the_pocket_the_cut_makes() {
        // a thin neck: a 7 mm wide outline with a 5 mm clearance is cut 17 mm wide
        let outline = rect(7.0, 20.0);
        let t = tool(&outline, 5.0);
        let pocket = pocket_for_tool(&t, 2.0, 1.0).unwrap();
        let spec = spec_2x1();
        let (outer, holes) = pocket_rings(&pocket, &spec).unwrap();
        assert!(holes.is_empty(), "a plain outline has no holes");
        let xs: Vec<f64> = outer.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = outer.iter().map(|p| p.y).collect();
        let (min_x, max_x) = (
            xs.iter().cloned().fold(f64::INFINITY, f64::min),
            xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        assert!(
            (max_x - min_x - 17.0).abs() < 1e-6,
            "neck width {}",
            max_x - min_x
        );
        assert!(
            (max_y - min_y - 30.0).abs() < 1e-6,
            "length {}",
            max_y - min_y
        );
        // the bin loses that ring at 20 mm: 17 x 30 x 20 mm3
        let shell = build_bin(&spec, &[]).unwrap();
        let bin = build_bin(&spec, &[pocket]).unwrap();
        assert_close(
            shell.volume() - bin.volume(),
            17.0 * 30.0 * 20.0,
            1e-6,
            "ring cut",
        );
    }

    #[test]
    fn a_ring_taller_than_the_interior_is_reported_clipped() {
        // 2 x 1 at margin 5: interior 31.5 mm high; a 40 x 60 outline with clearance 1
        let outline = rect(40.0, 60.0);
        let t = tool(&outline, 1.0);
        let pocket = pocket_for_tool(&t, 2.0, 1.0).unwrap();
        let spec = BinSpec {
            margin_mm: 5.0,
            ..spec_2x1()
        };
        let (outer, _) = pocket_rings(&pocket, &spec).unwrap();
        let ys: Vec<f64> = outer.iter().map(|p| p.y).collect();
        let (min_y, max_y) = (
            ys.iter().cloned().fold(f64::INFINITY, f64::min),
            ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        );
        assert!(
            (max_y - min_y - 31.5).abs() < 1e-6,
            "clipped height {}",
            max_y - min_y
        );
        assert!((min_y - 5.25).abs() < 1e-6, "top on the interior {}", min_y);
    }

    #[test]
    fn the_bridged_bin_cuts_the_grown_outline() {
        let outline = rect(40.0, 20.0);
        let t = tool(&outline, 1.0);
        let pocket = pocket_for_tool(&t, 2.0, 1.0).unwrap();
        let spec = spec_2x1();
        let shell = build_bin(&spec, &[]).unwrap();
        let bin = build_bin(&spec, &[pocket]).unwrap();
        // 42 x 22 pocket at 20 mm
        assert_close(
            shell.volume() - bin.volume(),
            42.0 * 22.0 * 20.0,
            1e-6,
            "grown cut",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_rectangular_pocket_removes_exactly_its_prism_at_any_footprint() {
        let spec = spec_2x1();
        let shell = build_bin(&spec, &[]).unwrap();
        for (w, h, depth, ideal) in [
            (42.0, 22.0, 20.0, 18480.0),
            (42.0, 22.0, 10.0, 9240.0),
            (42.0, 22.0, 5.0, 4620.0),
            (20.0, 10.0, 20.0, 4000.0),
        ] {
            let mut pocket = rect_pocket(42.0, 21.0, w, h);
            pocket.depth_override = Some(depth);
            let bin = build_bin(&spec, &[pocket]).unwrap();
            assert_close(shell.volume() - bin.volume(), ideal, 1e-6, "prism cut");
        }
    }

    fn bbox_centre(points: &[sporvaerk_core::Point]) -> (f64, f64) {
        let min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0)
    }

    fn extent(points: &[sporvaerk_core::Point]) -> (f64, f64) {
        let min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        (max_x - min_x, max_y - min_y)
    }

    #[test]
    fn a_placed_tool_lands_centred_on_the_named_centre() {
        let outline = rect(40.0, 20.0);
        let t = tool(&outline, 1.0);
        let pocket = placed_pocket(&t, (42.0, 21.0), 0.0).unwrap();
        let (cx, cy) = bbox_centre(&pocket.points);
        assert!((cx - 42.0).abs() < 1e-6, "centre x {cx}");
        assert!((cy - 21.0).abs() < 1e-6, "centre y {cy}");
        let (w, h) = extent(&pocket.points);
        assert!((w - 42.0).abs() < 1e-6, "width {w}");
        assert!((h - 22.0).abs() < 1e-6, "height {h}");
    }

    #[test]
    fn a_quarter_turn_swaps_the_extents_and_keeps_the_centre() {
        let outline = rect(40.0, 20.0);
        let t = tool(&outline, 1.0);
        let pocket = placed_pocket(&t, (30.0, 30.0), 90.0).unwrap();
        let (w, h) = extent(&pocket.points);
        assert!((w - 22.0).abs() < 1e-6, "width {w}");
        assert!((h - 42.0).abs() < 1e-6, "height {h}");
        let (cx, cy) = bbox_centre(&pocket.points);
        assert!(
            (cx - 30.0).abs() < 1e-6 && (cy - 30.0).abs() < 1e-6,
            "centre {cx},{cy}"
        );
    }

    #[test]
    fn a_placed_tool_off_centre_cuts_a_bin_where_it_was_put() {
        let outline = rect(40.0, 20.0);
        let t = tool(&outline, 1.0);
        let pocket = placed_pocket(&t, (25.0, 21.0), 0.0).unwrap();
        let spec = spec_2x1();
        let shell = build_bin(&spec, &[]).unwrap();
        let bin = build_bin(&spec, &[pocket]).unwrap();
        assert_close(
            shell.volume() - bin.volume(),
            42.0 * 22.0 * 20.0,
            1e-6,
            "placed cut",
        );
        assert!(bin.is_watertight());
    }

    #[test]
    fn a_smoothed_outline_cuts_the_area_of_its_own_pocket() {
        let outline = rect(40.0, 20.0);
        let t = ToolPocket {
            smoothed: true,
            ..tool(&outline, 1.0)
        };
        let pocket = pocket_for_tool(&t, 2.0, 1.0).unwrap();
        // smoothing turns the sharp corners into a rounded ring: the pocket keeps its
        // bounding extent and cuts exactly its own polygon area
        assert!(pocket.points.len() > 4, "the corners were rounded");
        let area = shoelace(&pocket.points);
        assert!(
            (area - 42.0 * 22.0).abs() < 20.0,
            "smoothed area {area:.4} stays near the sharp 924"
        );
        let spec = BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            cutout_depth: 20.0,
            ..BinSpec::default()
        };
        let bin = build_bin(&spec, &[pocket]).unwrap();
        let bare = build_bin(&spec, &[]).unwrap();
        assert_close(
            bare.volume() - bin.volume(),
            area * 20.0,
            0.01,
            "smoothed cut",
        );
        assert!(bin.is_watertight());
    }

    fn shoelace(pts: &[sporvaerk_core::Point]) -> f64 {
        let mut sum = 0.0;
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        (sum / 2.0).abs()
    }

    #[test]
    fn a_profile_turns_into_fractions_for_the_generator() {
        let outline = rect(40.0, 20.0);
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
        let t = ToolPocket {
            profile: Some(ToolProfile {
                axis_deg: 0.0,
                step_mm: 0.1,
                stations: &stations,
                rotation_deg: 0.0,
            }),
            depth_override: Some(20.0),
            ..tool(&outline, 1.0)
        };
        let pocket = pocket_for_tool(&t, 2.0, 1.0).unwrap();
        let prof = pocket.profile.unwrap();
        assert_eq!(prof.t_max, 20.0);
        assert_eq!(prof.stations.len(), 2);
        assert_eq!(prof.stations[0].f, 0.0);
        assert_eq!(prof.stations[1].f, 1.0);
        assert_eq!(prof.axis_deg, 0.0);
    }
}

/// Cut property tests: each shape removes the volume of its own outline (or the inscribed mesh
/// of its own curve, within the tessellation tolerance), and every solid is watertight.
#[cfg(test)]
mod cut_tests {
    use super::*;
    use crate::cuts::{cut_cutter, resolve_depth};
    use crate::shell::{GF_BASE_HEIGHT, build_shell};
    use sporvaerk_core::{
        CURVE_TOLERANCE_MM, Cut, CutShape, Point, arc_segments, corner_segments, sphere_dish_depth,
        sphere_rim_radius,
    };

    fn spec() -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            ..BinSpec::default()
        }
    }

    /// The shell minus one cut, in the solid frame.
    fn cut(hole: Cut) -> f64 {
        let sp = spec();
        let outer_w = sp.grid_x * shell::GF_GRID - 0.5;
        let outer_h = sp.grid_y * shell::GF_GRID - 0.5;
        let wall_top_z = sp.height_units * shell::GF_HEIGHT_UNIT;
        let max_depth = wall_top_z - GF_BASE_HEIGHT - 2.0;
        let body = build_shell(&sp);
        let depth = resolve_depth(hole.depth_override, None, sp.cutout_depth, max_depth);
        let to_solid = |p: Point| layout_to_solid(p, outer_w, outer_h);
        let cutter = cut_cutter(&hole, depth, wall_top_z, &to_solid).unwrap();
        body.volume() - body.difference(&cutter).volume()
    }

    fn assert_close(actual: f64, expected: f64, tol: f64, what: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{what}: got {actual:.6}, expected {expected:.6} (tol {tol})"
        );
    }

    fn at_centre(shape: CutShape, radius: f64) -> Cut {
        Cut {
            x: 42.0,
            y: 21.0,
            radius,
            shape,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
            pinned_to: None,
            group: None,
        }
    }

    /// The area of a regular n-gon inscribed in a circle of radius r.
    fn ngon_area(n: usize, r: f64) -> f64 {
        0.5 * n as f64 * r * r * (2.0 * std::f64::consts::PI / n as f64).sin()
    }

    #[test]
    fn a_ball_dish_is_capped_at_the_ball_diameter_less_the_rim_margin() {
        assert!((sphere_dish_depth(10.0, 20.0) - 19.5).abs() < 1e-12);
        assert!((sphere_dish_depth(10.0, 8.0) - 8.0).abs() < 1e-12);
        assert!((sphere_dish_depth(0.2, 20.0) - 0.2).abs() < 1e-12);
        let r = sphere_rim_radius(10.0, 19.5);
        assert!((r - 3.1225).abs() < 1e-3, "rim {r}");
    }

    #[test]
    fn a_ball_dish_removes_its_sphere_cap() {
        // the ideal cap for r10 at 19.5 mm is pi*d^2*(3r-d)/3 = 4181.07 mm3; the mesh is the
        // inscribed polyhedron, so it lands just below the ideal and within 1 % of it
        let ideal = std::f64::consts::PI * 19.5 * 19.5 * (30.0 - 19.5) / 3.0;
        let c = cut(at_centre(CutShape::Circle, 10.0));
        assert!(
            c > ideal * 0.99 && c <= ideal * 1.001,
            "ball dish cut {c}, ideal {ideal}"
        );
    }

    #[test]
    fn a_drill_removes_the_inscribed_prism_of_its_radius() {
        for r in [2.0_f64, 5.0, 8.0] {
            let n = arc_segments(r, CURVE_TOLERANCE_MM);
            let expected = ngon_area(n, r) * 20.0;
            let c = cut(at_centre(CutShape::Cylinder, r));
            assert!(
                (c - expected).abs() < 1e-3,
                "r={r}: drill cut {c}, prism {expected} ({n} segments)"
            );
            // the chord error holds the tolerance: the polygon is within the sagitta of the
            // true circle, so the cut is below the ideal by less than its tolerance slab
            let ideal = std::f64::consts::PI * r * r * 20.0;
            let slab = 2.0 * std::f64::consts::PI * r * CURVE_TOLERANCE_MM * 20.0;
            assert!(
                ideal - c <= slab,
                "r={r}: cut {c} more than a tolerance below {ideal}"
            );
        }
    }

    #[test]
    fn square_and_rectangle_remove_exactly_their_boxes() {
        let sq = cut(at_centre(CutShape::Square, 5.0));
        assert_close(sq, 10.0 * 10.0 * 20.0, 1e-6, "square cut");
        let mut rect = at_centre(CutShape::Rectangle, 1.0);
        rect.width = Some(12.0);
        rect.height = Some(8.0);
        assert_close(cut(rect), 12.0 * 8.0 * 20.0, 1e-6, "rectangle cut");
    }

    #[test]
    fn the_outline_shapes_remove_the_area_of_their_own_rounded_rectangle() {
        for (shape, radius, w, h, r) in [
            (CutShape::Stadium, 1.0, 24.0, 10.0, Some(5.0)),
            (CutShape::RoundedSquare, 1.0, 12.0, 12.0, Some(2.4)),
            (CutShape::Square, 5.0, 10.0, 10.0, Some(0.0)),
        ] {
            let mut c = at_centre(shape, radius);
            c.width = Some(w);
            c.height = Some(h);
            // the outline is the one rounded rectangle: its points give the exact cut area
            let pts = crate::cuts::rounded_rect_pts(w, h, r.unwrap());
            let mut area = 0.0;
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                area += a.x * b.y - b.x * a.y;
            }
            let area = (area / 2.0).abs();
            let got = cut(c);
            assert!(
                (got - area * 20.0).abs() < 1e-3,
                "{shape:?}: cut {got} vs outline {:.4} * 20",
                area
            );
            // and the outline's chord error is inside the tolerance
            let n = corner_segments(r.unwrap(), CURVE_TOLERANCE_MM);
            if r.unwrap() > 0.0 {
                // a chord of central angle theta has sagitta r * (1 - cos(theta / 2))
                let theta = std::f64::consts::FRAC_PI_2 / n as f64;
                let sagitta = r.unwrap() * (1.0 - (theta / 2.0).cos());
                assert!(
                    sagitta <= CURVE_TOLERANCE_MM + 1e-12,
                    "corner sagitta {sagitta}"
                );
            }
        }
    }

    #[test]
    fn a_filleted_rectangle_removes_its_profile_less_the_two_fillets() {
        let mut fr = at_centre(CutShape::FilletedRectangle, 1.0);
        fr.width = Some(12.0);
        fr.height = Some(20.0);
        let c = cut(fr);
        // the box is 12 x 20 x 20 = 4800; two quarter-round bottom fillets of r = min(12/3,
        // 20/2) = 4 remove 2 * (r^2 - pi r^2 / 4) = 2 * 16 * (1 - pi/4) = 6.867 per mm of
        // length, times the 20 mm length = 137.35; the mesh fillets are inscribed polygons so
        // the cut lands just below the ideal: the fillet is an inscribed polygon, so the
        // cutter is a hair smaller than the true round profile
        let ideal = 12.0 * 20.0 * 20.0 - 2.0 * 16.0 * (1.0 - std::f64::consts::PI / 4.0) * 20.0;
        assert!(
            c <= ideal + 1e-6 && c > ideal * 0.999,
            "filleted cut {c}, ideal {ideal}"
        );
    }

    #[test]
    fn a_hole_depth_override_wins_over_the_placement_and_the_bin() {
        let max_depth = 28.0 - GF_BASE_HEIGHT - 2.0;
        assert_eq!(resolve_depth(Some(12.0), Some(9.0), 20.0, max_depth), 12.0);
        assert_eq!(resolve_depth(None, Some(9.0), 20.0, max_depth), 9.0);
        assert_eq!(resolve_depth(None, None, 20.0, max_depth), 20.0);
        assert_eq!(resolve_depth(Some(1.0), None, 20.0, max_depth), 5.0);
        assert_eq!(resolve_depth(Some(99.0), None, 20.0, 10.0), 10.0);
    }

    #[test]
    fn a_hole_cuts_the_shell_through_its_own_pocket() {
        let mut pocket = Pocket {
            points: vec![
                Point { x: 22.0, y: 11.0 },
                Point { x: 62.0, y: 11.0 },
                Point { x: 62.0, y: 31.0 },
                Point { x: 22.0, y: 31.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            // beside the pocket, not inside it: a hole in already-removed space cuts nothing
            finger_holes: vec![Cut {
                x: 42.0,
                y: 4.0,
                radius: 6.0,
                shape: CutShape::Circle,
                width: None,
                height: None,
                rotation: 0.0,
                corner_radius: None,
                depth_override: None,
                pinned_to: None,
                group: None,
            }],
        };
        let sp = spec();
        let with = build_bin(&sp, &[pocket.clone()]).unwrap();
        pocket.finger_holes.clear();
        let without = build_bin(&sp, &[pocket]).unwrap();
        assert!(
            with.volume() < without.volume(),
            "the finger hole cut nothing: {} vs {}",
            with.volume(),
            without.volume()
        );
        assert!(with.is_watertight());
    }

    #[test]
    fn all_seven_shapes_build_a_valid_manifold() {
        for (shape, radius) in [
            (CutShape::Circle, 10.0),
            (CutShape::Cylinder, 5.0),
            (CutShape::Square, 5.0),
            (CutShape::Rectangle, 1.0),
            (CutShape::FilletedRectangle, 1.0),
            (CutShape::Stadium, 1.0),
            (CutShape::RoundedSquare, 1.0),
        ] {
            let mut h = at_centre(shape, radius);
            if !matches!(
                shape,
                CutShape::Circle | CutShape::Cylinder | CutShape::Square
            ) {
                h.width = Some(12.0);
                h.height = Some(12.0);
            }
            let sp = spec();
            let outer_w = sp.grid_x * shell::GF_GRID - 0.5;
            let outer_h = sp.grid_y * shell::GF_GRID - 0.5;
            let wall_top_z = sp.height_units * shell::GF_HEIGHT_UNIT;
            let max_depth = wall_top_z - GF_BASE_HEIGHT - 2.0;
            let depth = resolve_depth(None, None, sp.cutout_depth, max_depth);
            let cutter = cut_cutter(&h, depth, wall_top_z, &|p: Point| {
                layout_to_solid(p, outer_w, outer_h)
            });
            let cutter = cutter.unwrap_or_else(|| panic!("no cutter for {shape:?}"));
            assert!(!cutter.is_empty(), "{shape:?} cutter is empty");
            assert_eq!(format!("{:?}", cutter.status()), "NoError", "{shape:?}");
        }
    }
}

/// Chamfer property tests: a bevel removes a bounded volume around its feature, never
/// breaches a pocket floor, and every bevelled bin is watertight.
#[cfg(test)]
mod chamfer_tests {
    use super::*;

    fn spec(chamfer: f64) -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            cutout_chamfer: chamfer,
            ..BinSpec::default()
        }
    }

    fn pocket() -> Pocket {
        Pocket {
            points: vec![
                Point { x: 21.0, y: 10.0 },
                Point { x: 63.0, y: 10.0 },
                Point { x: 63.0, y: 32.0 },
                Point { x: 21.0, y: 32.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: Vec::new(),
        }
    }

    #[test]
    fn the_chamfer_width_is_clamped_to_the_pocket_floor() {
        assert_eq!(effective_chamfer(0.8, 20.0), 0.8);
        assert!((effective_chamfer(2.0, 1.6) - 0.6).abs() < 1e-12);
        assert_eq!(effective_chamfer(2.0, 1.0), 0.0);
    }

    #[test]
    fn a_bevel_removes_a_bounded_wedge_around_the_pocket() {
        let base = build_bin(&spec(0.0), &[pocket()]).unwrap().volume();
        // a bevel of width c around a 42 x 24 outline removes roughly (perimeter * c^2) / 2:
        // 132 * 4 / 2 = 264 for c = 2 on a straight edge, with the corners adding a little
        let perimeter = 2.0 * (42.0 + 24.0);
        let mut previous = 0.0;
        for chamfer in [0.5, 1.0, 2.0, 4.0] {
            let b = build_bin(&spec(chamfer), &[pocket()]).unwrap();
            let bevel = base - b.volume();
            assert!(
                bevel > previous,
                "chamfer {chamfer}: bevel {bevel} did not grow"
            );
            previous = bevel;
            assert!(
                bevel < perimeter * chamfer * chamfer / 2.0 * 1.5,
                "chamfer {chamfer}: bevel {bevel} exceeds the wedge bound"
            );
            assert!(b.is_watertight(), "chamfer {chamfer} is not watertight");
        }
    }

    #[test]
    fn a_chamfer_is_the_same_width_all_the_way_round_an_outline() {
        // an L: a 60 x 10 arm on a 20 x 20 leg. Its 2 mm bevel opens the top face by the
        // outline's own offset (area 800 + perimeter 160 * 2 + corners ~ 1120 mm2). An affine
        // scale of the outline — what the frustum did — opens the inner edge of the arm by
        // nothing and gives 800 * 64/60 * 24/20 = 1024 mm2: the 0.01 mm bevel the plier showed
        // along its sides.
        let mut p = pocket();
        p.points = vec![
            Point { x: 12.0, y: 12.0 },
            Point { x: 72.0, y: 12.0 },
            Point { x: 72.0, y: 22.0 },
            Point { x: 32.0, y: 22.0 },
            Point { x: 32.0, y: 32.0 },
            Point { x: 12.0, y: 32.0 },
        ];
        let s = spec(2.0);
        let outer_w = s.grid_x * shell::GF_GRID - 0.5;
        let outer_h = s.grid_y * shell::GF_GRID - 0.5;
        let wall_top_z = s.height_units * shell::GF_HEIGHT_UNIT;
        let bevel =
            chamfer::pocket_chamfer(&p, &s, 2.0, 20.0, wall_top_z, outer_w, outer_h).unwrap();
        // just under the top face: the opening is the outline offset by 2 mm on every side
        let top = bevel.slice(wall_top_z - 0.05);
        let area = top.area();
        assert!(
            area > 1070.0 && area < 1160.0,
            "the bevel's top opening is the outline offset, not a scale: {area}"
        );
        // and at the chamfer's floor the bevel is the outline itself: 60 x 10 + 20 x 10
        let floor = bevel.slice(wall_top_z - 2.0 + 0.05);
        assert!(
            (floor.area() - 800.0).abs() < 1.0,
            "floor area {}",
            floor.area()
        );
    }

    #[test]
    fn a_chamfer_without_a_pocket_cuts_nothing_extra() {
        let plain = build_bin(&spec(0.0), &[]).unwrap().volume();
        let bevel = build_bin(&spec(2.0), &[]).unwrap().volume();
        assert!((plain - bevel).abs() < 1e-9, "plain {plain} bevel {bevel}");
    }

    #[test]
    fn a_deep_chamfer_is_clamped_to_the_pocket_floor() {
        let clamped = build_bin(&spec(19.0), &[pocket()]).unwrap();
        let over = build_bin(&spec(30.0), &[pocket()]).unwrap();
        assert!((clamped.volume() - over.volume()).abs() < 1e-6);
        assert_eq!(over.status(), "NoError");
        assert!(over.is_watertight());
    }

    #[test]
    fn a_cut_is_chamfered_too() {
        let mut p = pocket();
        p.finger_holes = vec![sporvaerk_core::Cut {
            x: 42.0,
            y: 8.0,
            radius: 3.0,
            shape: sporvaerk_core::CutShape::Cylinder,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
            pinned_to: None,
            group: None,
        }];
        let base = build_bin(&spec(0.0), &[p.clone()]).unwrap().volume();
        for chamfer in [0.8, 2.0] {
            let b = build_bin(&spec(chamfer), &[p.clone()]).unwrap();
            assert!(base - b.volume() > 0.0, "chamfer {chamfer} cut nothing");
            assert!(b.is_watertight(), "chamfer {chamfer}");
        }
    }

    #[test]
    fn a_ball_dish_rim_is_inside_its_radius() {
        // the chamfer ring sits on the dish rim, not on the ball equator
        let r = crate::cuts::dish_rim_radius(6.0, 20.0);
        assert!(r > 0.0 && r <= 6.0, "rim radius {r}");
        let mut p = pocket();
        p.finger_holes = vec![sporvaerk_core::Cut {
            x: 42.0,
            y: 8.0,
            radius: 6.0,
            shape: sporvaerk_core::CutShape::Circle,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
            pinned_to: None,
            group: None,
        }];
        let base = build_bin(&spec(0.0), &[p.clone()]).unwrap().volume();
        let bevel = base - build_bin(&spec(0.8), &[p.clone()]).unwrap().volume();
        assert!(bevel > 0.0, "the dish chamfer cut nothing");
    }

    #[test]
    fn chamfered_bins_stay_valid_manifolds() {
        for chamfer in [0.0, 0.8, 2.0, 5.0] {
            let b = build_bin(&spec(chamfer), &[pocket()]).unwrap();
            assert_eq!(b.status(), "NoError", "chamfer {chamfer}");
            assert!(b.is_watertight(), "chamfer {chamfer}");
            assert!(!b.stl().unwrap().is_empty());
        }
    }
}

/// Channel property tests: a channel is a bin-level scoop, clipped to the interior, beveled
/// like a hole, and valid in every shape.
#[cfg(test)]
mod channel_tests {
    use super::*;
    use sporvaerk_core::{CURVE_TOLERANCE_MM, CutShape, arc_segments};

    fn spec(channels: Vec<sporvaerk_core::Cut>) -> BinSpec {
        BinSpec {
            grid_x: 2.0,
            grid_y: 1.0,
            height_units: 4.0,
            magnets: false,
            stacking_lip: false,
            cutout_depth: 20.0,
            channels,
            ..BinSpec::default()
        }
    }

    fn channel(shape: CutShape, radius: f64) -> sporvaerk_core::Cut {
        sporvaerk_core::Cut {
            x: 42.0,
            y: 21.0,
            radius,
            shape,
            width: None,
            height: None,
            rotation: 0.0,
            corner_radius: None,
            depth_override: None,
            pinned_to: None,
            group: None,
        }
    }

    #[test]
    fn a_channel_cuts_an_empty_bin_by_its_own_area() {
        let shell = build_bin(&spec(vec![]), &[]).unwrap().volume();
        let with = build_bin(&spec(vec![channel(CutShape::Cylinder, 5.0)]), &[])
            .unwrap()
            .volume();
        let n = arc_segments(5.0, CURVE_TOLERANCE_MM);
        let prism = 0.5 * n as f64 * 25.0 * (2.0 * std::f64::consts::PI / n as f64).sin() * 20.0;
        assert!(
            ((shell - with) - prism).abs() < 1e-3,
            "channel cut {} vs prism {prism}",
            shell - with
        );
        assert!(with > 0.0);
    }

    #[test]
    fn a_channel_in_the_wall_margin_is_clipped_to_the_interior() {
        // a channel centre inside the wall keep-out cuts less than one at the centre: the
        // cutter is intersected with the interior prism, so the overhang is never removed
        let centre = build_bin(&spec(vec![channel(CutShape::Cylinder, 5.0)]), &[])
            .unwrap()
            .volume();
        let mut wall = channel(CutShape::Cylinder, 5.0);
        wall.x = 2.0;
        let clipped = build_bin(&spec(vec![wall]), &[]).unwrap();
        assert!(
            clipped.volume() > centre,
            "the wall channel removed more than the centre one: {} vs {centre}",
            clipped.volume()
        );
        assert!(clipped.is_watertight());
        // and it stayed a valid solid: the clip does not cut through the shell
        assert_eq!(clipped.status(), "NoError");
    }

    #[test]
    fn a_tool_cut_near_the_wall_is_clipped_like_a_bin_channel() {
        let mut cut = channel(CutShape::Cylinder, 5.0);
        cut.x = 2.0;
        let mut pocket = Pocket {
            points: vec![
                Point { x: 21.0, y: 10.0 },
                Point { x: 63.0, y: 10.0 },
                Point { x: 63.0, y: 32.0 },
                Point { x: 21.0, y: 32.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: vec![cut.clone()],
        };
        let tool_cut = build_bin(&spec(vec![]), std::slice::from_ref(&pocket)).unwrap();
        pocket.finger_holes.clear();
        let bin_cut = build_bin(&spec(vec![cut]), &[pocket]).unwrap();
        assert!((tool_cut.volume() - bin_cut.volume()).abs() < 1e-6);
        assert!(tool_cut.is_watertight());
    }

    #[test]
    fn a_channel_is_bevelled_and_clipped_too() {
        let plain = build_bin(&spec(vec![channel(CutShape::Cylinder, 5.0)]), &[])
            .unwrap()
            .volume();
        let bevelled = build_bin(
            &BinSpec {
                cutout_chamfer: 0.8,
                ..spec(vec![channel(CutShape::Cylinder, 5.0)])
            },
            &[],
        )
        .unwrap();
        assert!(bevelled.volume() < plain, "the channel bevel cut nothing");
        assert!(bevelled.is_watertight());
    }

    #[test]
    fn a_channel_cuts_alongside_a_pocket() {
        let pocket = Pocket {
            points: vec![
                Point { x: 21.0, y: 10.0 },
                Point { x: 63.0, y: 10.0 },
                Point { x: 63.0, y: 32.0 },
                Point { x: 21.0, y: 32.0 },
            ],
            holes: Vec::new(),
            depth_override: None,
            profile: None,
            finger_holes: Vec::new(),
        };
        let mut c = channel(CutShape::Cylinder, 4.0);
        c.y = 6.0;
        let with = build_bin(&spec(vec![c]), std::slice::from_ref(&pocket)).unwrap();
        let pocket_only = build_bin(&spec(vec![]), &[pocket]).unwrap();
        assert!(with.volume() < pocket_only.volume());
        assert_eq!(with.status(), "NoError");
        assert!(with.is_watertight());
    }

    #[test]
    fn channels_stay_valid_manifolds_in_every_shape() {
        for shape in [
            CutShape::Circle,
            CutShape::Cylinder,
            CutShape::Square,
            CutShape::Rectangle,
            CutShape::FilletedRectangle,
            CutShape::Stadium,
            CutShape::RoundedSquare,
        ] {
            let mut c = channel(shape, 1.0);
            if !matches!(
                shape,
                CutShape::Circle | CutShape::Cylinder | CutShape::Square
            ) {
                c.width = Some(12.0);
                c.height = Some(12.0);
            }
            let b = build_bin(&spec(vec![c]), &[]).unwrap();
            assert_eq!(b.status(), "NoError", "{shape:?}");
            assert!(b.is_watertight(), "{shape:?}");
        }
    }
}
