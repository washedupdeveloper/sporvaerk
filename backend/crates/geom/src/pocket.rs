//! Pocket cutters: one flat extrusion, or one with a shaped floor for a profiled tool.

use crate::shell::extrude;
use crate::spec::{BinSpec, Pocket};
use manifold_rust::cross_section::CrossSection;
use manifold_rust::linalg::{Vec2, Vec3};
use manifold_rust::manifold::Manifold;
use manifold_rust::types::MeshGL64;
use sporvaerk_core::{MIN_POCKET_DEPTH_MM, ThicknessStation, resolve_pocket_depth, station_depth};

/// The inset of the pocket clip rectangle: the wall thickness, or the lip's inward reach.
pub fn bin_interior_inset(wall_thickness: f64, stacking_lip: bool) -> f64 {
    sporvaerk_core::bin_interior_inset(wall_thickness, stacking_lip)
}

/// The clip rectangle of the bin interior, as a cross-section in the solid's frame.
pub fn interior_rect(spec: &BinSpec) -> CrossSection {
    let outer_w = spec.grid_x * crate::shell::GF_GRID - 0.5;
    let outer_h = spec.grid_y * crate::shell::GF_GRID - 0.5;
    let inset =
        sporvaerk_core::interior_inset(spec.wall_thickness, spec.stacking_lip, spec.margin_mm);
    let hw = outer_w / 2.0 - inset;
    let hh = outer_h / 2.0 - inset;
    CrossSection::from_polygon_with_fill_rule(
        vec![
            Vec2::new(-hw, -hh),
            Vec2::new(hw, -hh),
            Vec2::new(hw, hh),
            Vec2::new(-hw, hh),
        ],
        2,
    )
}

/// The pocket outline as a cross-section in the solid's frame, clipped to the interior.
/// Returns None when nothing of the outline survives the clip.
pub fn pocket_section(
    p: &Pocket,
    outer_w: f64,
    outer_h: f64,
    clip: &CrossSection,
) -> Option<CrossSection> {
    if p.points.len() < 3 {
        return None;
    }
    let mut rings: Vec<Vec<Vec2>> = Vec::new();
    rings.push(
        p.points
            .iter()
            .map(|pt| {
                let q = crate::layout_to_solid(*pt, outer_w, outer_h);
                Vec2::new(q.x, q.y)
            })
            .collect(),
    );
    for hole in &p.holes {
        if hole.len() >= 3 {
            rings.push(
                hole.iter()
                    .map(|pt| {
                        let q = crate::layout_to_solid(*pt, outer_w, outer_h);
                        Vec2::new(q.x, q.y)
                    })
                    .collect(),
            );
        }
    }
    // The solid mirrors y, which flips the winding of every ring. `CrossSection::new` is a
    // Positive-fill union: an outer ring must be CCW and a hole CW there or the region is
    // empty. Normalise each ring's winding before building the section.
    for (i, ring) in rings.iter_mut().enumerate() {
        let area = signed_area(ring);
        let want_ccw = i == 0;
        if (area > 0.0) != want_ccw {
            ring.reverse();
        }
    }
    let cs = CrossSection::new(rings);
    if cs.area() <= 0.0 {
        return None;
    }
    let clipped = cs.intersection(clip);
    if clipped.area() <= 0.0 {
        return None;
    }
    // the clip can split the outline: keep the largest piece
    let pieces = clipped.decompose();
    if pieces.len() <= 1 {
        Some(clipped)
    } else {
        pieces
            .into_iter()
            .max_by(|a, b| a.area().partial_cmp(&b.area()).unwrap())
    }
}

/// How finely the floor of a profiled pocket is meshed, mm.
const FLOOR_MESH_MM: f64 = 1.0;
/// How far either way along the axis a floor read from photos is evened out, mm.
const FLOOR_EVEN_MM: f64 = 3.0;
/// Where the outline's width across the axis is read, to scale the cross shape by.
const WIDTH_SAMPLES: usize = 64;

/// The floor of a profiled pocket: a smooth surface through the depths along the profile axis,
/// curved across it where a cross shape is known.
pub struct Floor {
    /// The axis in the solid's frame, as (cos, sin).
    axis: (f64, f64),
    /// (position along the axis, depth).
    along: Vec<(f64, f64)>,
    /// (part of the width from one side, rise as a part of the width).
    cross: Vec<(f64, f64)>,
    /// Which points of `along` and `cross` are sharp turns.
    sharp: [Vec<bool>; 2],
    /// The pocket's outline in the solid's frame, and the radius the floor turns up into it.
    walls: Vec<Vec<[f64; 2]>>,
    fillet: f64,
    /// (position along the axis, middle of the outline across it) and (position, its width).
    middle: Vec<(f64, f64)>,
    width: Vec<(f64, f64)>,
}

impl Floor {
    /// The cut depth under a point of the solid's frame.
    pub fn depth(&self, x: f64, y: f64) -> f64 {
        let deep = self.section_depth(x, y);
        // a round from the floor up into the wall, met short of upright: the mesh can't follow
        // an upright curve without teeth, and the viewer smears it up the wall
        let out = 0.85 * (self.fillet - self.from_wall(x, y));
        if out <= 0.0 {
            return deep;
        }
        let rise = self.fillet - (self.fillet * self.fillet - out * out).max(0.0).sqrt();
        (deep - rise).max(MIN_POCKET_DEPTH_MM.min(deep))
    }

    /// How far a point is from the nearest wall; past the radius when there is no rounding.
    fn from_wall(&self, x: f64, y: f64) -> f64 {
        let mut near = self.fillet;
        for ring in &self.walls {
            for (i, a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
                let long = ex * ex + ey * ey;
                let t = if long > 0.0 {
                    (((x - a[0]) * ex + (y - a[1]) * ey) / long).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                near = near.min((x - a[0] - t * ex).hypot(y - a[1] - t * ey));
            }
        }
        near
    }

    /// The depth the two cross sections ask for, before the corner is rounded.
    fn section_depth(&self, x: f64, y: f64) -> f64 {
        let (c, s) = self.axis;
        let (u, v) = (x * c + y * s, x * s - y * c);
        let along = |u| curve(&self.along, &self.sharp[0], u);
        // photos (the only floors with rounded corners) leave small ridges: take a weighted
        // mean of the floor nearby, the nearest counting most
        let deep = if self.fillet > 0.0 {
            let near = (-6..=6)
                .map(|k| along(u + k as f64 * FLOOR_EVEN_MM / 6.0) * f64::from(7 - i32::abs(k)));
            near.sum::<f64>() / 49.0
        } else {
            along(u)
        };
        if self.cross.is_empty() {
            return deep;
        }
        let width = curve(&self.width, &[], u);
        if width <= 1e-9 {
            return deep;
        }
        let across = ((v - curve(&self.middle, &[], u)) / width + 0.5).clamp(0.0, 1.0);
        let rise = curve(&self.cross, &self.sharp[1], across);
        (deep - rise * width).max(MIN_POCKET_DEPTH_MM.min(deep))
    }

    /// A slab over the outline, level at `top` above and on the floor below: a regular grid
    /// along the axis, so creases run straight and the rounded corners are sampled evenly.
    fn slab(&self, top: f64) -> Manifold {
        let (c, s) = self.axis;
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in self.walls.iter().flatten() {
            for (i, at) in [p[0] * c + p[1] * s, p[0] * s - p[1] * c]
                .into_iter()
                .enumerate()
            {
                // a margin, so the outline's own walls do the cutting
                (lo[i], hi[i]) = (lo[i].min(at - 1.0), hi[i].max(at + 1.0));
            }
        }
        let [nu, nv] = [0, 1].map(|i| ((hi[i] - lo[i]) / FLOOR_MESH_MM).ceil() as usize);
        let mut points = Vec::with_capacity((nu + 1) * (nv + 1) * 6);
        for under in [true, false] {
            for i in 0..=nu {
                for j in 0..=nv {
                    let u = lo[0] + (hi[0] - lo[0]) * i as f64 / nu as f64;
                    let v = lo[1] + (hi[1] - lo[1]) * j as f64 / nv as f64;
                    // the change of frame is a mirroring, its own inverse
                    let (x, y) = (u * c + v * s, u * s - v * c);
                    let z = if under { top - self.depth(x, y) } else { top };
                    points.extend([x, y, z]);
                }
            }
        }
        let at = |side: usize, i: usize, j: usize| ((side * (nu + 1) + i) * (nv + 1) + j) as u64;
        let mut tris = Vec::new();
        let mut quad = |[a, b, c, d]: [u64; 4]| tris.extend([a, b, c, a, c, d]);
        for i in 0..nu {
            for j in 0..nv {
                quad([
                    at(0, i, j),
                    at(0, i + 1, j),
                    at(0, i + 1, j + 1),
                    at(0, i, j + 1),
                ]);
                quad([
                    at(1, i, j),
                    at(1, i, j + 1),
                    at(1, i + 1, j + 1),
                    at(1, i + 1, j),
                ]);
            }
            quad([at(0, i, 0), at(1, i, 0), at(1, i + 1, 0), at(0, i + 1, 0)]);
            quad([
                at(0, i, nv),
                at(0, i + 1, nv),
                at(1, i + 1, nv),
                at(1, i, nv),
            ]);
        }
        for j in 0..nv {
            quad([at(0, 0, j), at(0, 0, j + 1), at(1, 0, j + 1), at(1, 0, j)]);
            quad([
                at(0, nu, j),
                at(1, nu, j),
                at(1, nu, j + 1),
                at(0, nu, j + 1),
            ]);
        }
        Manifold::from_mesh_gl64(&MeshGL64 {
            num_prop: 3,
            vert_properties: points,
            tri_verts: tris,
            ..Default::default()
        })
    }

    /// The shallowest the floor gets.
    pub fn shallowest(&self) -> f64 {
        let deep = self.along.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let rise = self.cross.iter().map(|p| p.1).fold(0.0, f64::max);
        let wide = self.width.iter().map(|p| p.1).fold(0.0, f64::max);
        (deep - rise * wide - self.fillet).max(MIN_POCKET_DEPTH_MM.min(deep))
    }
}

/// A smooth curve through points sorted by x that never overshoots them (Fritsch–Carlson),
/// held level past both ends. A sharp point is run into straight, leaving a crease there.
fn curve(points: &[(f64, f64)], sharp: &[bool], x: f64) -> f64 {
    let n = points.len();
    let i = points.partition_point(|p| p.0 <= x);
    if i == 0 {
        return points[0].1;
    }
    if i == n {
        return points[n - 1].1;
    }
    // two points at one place are a step: nothing runs smoothly into it
    let secant = |k: usize| {
        let wide = points[k + 1].0 - points[k].0;
        if wide <= 1e-9 {
            0.0
        } else {
            (points[k + 1].1 - points[k].1) / wide
        }
    };
    // the slope at point `k`, seen from the segment `of`
    let slope = |k: usize, of: usize| {
        if sharp.get(k) == Some(&true) && points[of + 1].0 - points[of].0 > 1e-9 {
            return secant(of);
        }
        if k == 0 || k == n - 1 || points[k + 1].0 - points[k].0 <= 1e-9 {
            return 0.0;
        }
        let (before, after) = (secant(k - 1), secant(k));
        if before * after <= 0.0 {
            0.0
        } else {
            2.0 * before * after / (before + after)
        }
    };
    let ((x0, y0), (x1, y1)) = (points[i - 1], points[i]);
    let h = x1 - x0;
    let t = (x - x0) / h;
    let (t2, t3) = (t * t, t * t * t);
    y0 * (2.0 * t3 - 3.0 * t2 + 1.0)
        + slope(i - 1, i - 1) * h * (t3 - 2.0 * t2 + t)
        + y1 * (3.0 * t2 - 2.0 * t3)
        + slope(i, i - 1) * h * (t3 - t2)
}

/// Each sample as `of` its neighbours and itself.
fn near(values: &[f64], of: impl Fn(&[f64]) -> f64) -> Vec<f64> {
    (0..values.len())
        .map(|i| of(&values[i.saturating_sub(3)..(i + 4).min(values.len())]))
        .collect()
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// The floor for a pocket with a profile, capped at its ceiling. None when the pocket is flat
/// (no profile, or one level at the ceiling with nothing to curve it).
pub fn profile_floor(
    p: &Pocket,
    spec: &BinSpec,
    max_depth: f64,
    outer_w: f64,
    outer_h: f64,
) -> Option<Floor> {
    let profile = p.profile.as_ref()?;
    if profile.stations.is_empty() || profile.t_max <= 0.0 {
        return None;
    }
    // the axis is in the tool frame; the solid mirrors y, so the angle negates
    let a = -profile.axis_deg.to_radians();
    let (c, s) = (a.cos(), a.sin());
    let ring: Vec<(f64, f64)> = p
        .points
        .iter()
        .map(|pt| {
            let q = crate::layout_to_solid(*pt, outer_w, outer_h);
            (q.x * c + q.y * s, q.x * s - q.y * c)
        })
        .collect();
    let u_min = ring.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let u_max = ring.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let span = u_max - u_min;
    if span <= 1e-9 {
        return None;
    }
    let ceiling = resolve_pocket_depth(p.depth_override, None, spec.cutout_depth, max_depth);
    let mut along: Vec<(f64, f64)> = profile
        .stations
        .iter()
        .map(|st| {
            let station = ThicknessStation {
                u: u_min + st.f.clamp(0.0, 1.0) * span,
                thickness_mm: st.thickness_mm,
            };
            (
                station.u,
                station_depth(&station, profile.t_max, profile.step_mm),
            )
        })
        .collect();
    along.sort_by(|a, b| a.0.total_cmp(&b.0));
    // a tool taller than the cut keeps its shape: its deepest point sits at the cut depth and
    // the rest rises from there, standing that much prouder of the bin
    let over = along.iter().map(|p| p.1).fold(ceiling, f64::max) - ceiling;
    for point in &mut along {
        point.1 = ceiling.min(MIN_POCKET_DEPTH_MM.max(point.1 - over));
    }
    let floor_at = |rise: f64| ceiling.min(MIN_POCKET_DEPTH_MM.max(rise));
    let mut sharp = [Vec::new(), Vec::new()];
    if !profile.length.is_empty() {
        // the stations only say how deep the pocket goes; the section shapes it from there
        let top = along.iter().map(|p| p.1).fold(0.0, f64::max);
        along = profile
            .length
            .iter()
            .map(|k| (u_min + k.at * span, floor_at(top - k.rise)))
            .collect();
        sharp[0] = profile.length.iter().map(|k| k.sharp).collect();
    }
    let strips = profile.cross.len() as f64;
    let cross: Vec<(f64, f64)> = if profile.width.is_empty() {
        let at = |k: usize| (k as f64 + 0.5) / strips;
        profile
            .cross
            .iter()
            .enumerate()
            .map(|(k, rise)| (at(k), *rise))
            .collect()
    } else {
        sharp[1] = profile.width.iter().map(|k| k.sharp).collect();
        profile.width.iter().map(|k| (k.at, k.rise)).collect()
    };
    if profile.fillet <= 0.0
        && cross.is_empty()
        && along.iter().all(|p| (p.1 - ceiling).abs() < 1e-9)
    {
        return None;
    }

    // how wide the outline is, and where its middle lies, all along the axis
    // the rounded corners at either end say nothing about the width, so they are left out
    let at: Vec<f64> = (0..WIDTH_SAMPLES)
        .map(|k| u_min + span * (0.06 + 0.88 * (k as f64 + 0.5) / WIDTH_SAMPLES as f64))
        .collect();
    let extents: Vec<(f64, f64)> = at
        .iter()
        .map(|&u| {
            let hits = (0..ring.len()).filter_map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                ((a.0 - u) * (b.0 - u) <= 0.0 && a.0 != b.0)
                    .then(|| a.1 + (b.1 - a.1) * (u - a.0) / (b.0 - a.0))
            });
            hits.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            })
        })
        .collect();
    let widths: Vec<f64> = extents.iter().map(|(lo, hi)| (hi - lo).max(0.0)).collect();
    let middles: Vec<f64> = extents.iter().map(|(lo, hi)| (lo + hi) / 2.0).collect();
    // never read wider than nearby, so a traced edge's noise does not reach the floor
    let low = near(&widths, |v| v.iter().copied().fold(f64::INFINITY, f64::min));
    Some(Floor {
        axis: (c, s),
        along,
        cross,
        sharp,
        walls: Vec::new(),
        fillet: profile.fillet.max(0.0),
        middle: at.iter().copied().zip(near(&middles, mean)).collect(),
        width: at.iter().copied().zip(near(&low, mean)).collect(),
    })
}

/// Cut the pocket: the flat extrusion, or one whose underside follows the profile's floor.
pub fn pocket_cutter(
    p: &Pocket,
    spec: &BinSpec,
    wall_top_z: f64,
    max_depth: f64,
    outer_w: f64,
    outer_h: f64,
) -> Option<Manifold> {
    let clip = interior_rect(spec);
    let cs = pocket_section(p, outer_w, outer_h, &clip)?;
    let solids = cs.to_polygons();

    if let Some(mut floor) = profile_floor(p, spec, max_depth, outer_w, outer_h) {
        floor.walls = solids
            .iter()
            .map(|ring| ring.iter().map(|v| [v.x, v.y]).collect())
            .collect();
        // the outline's prism, standing past the floor both ways, cut to shape by the slab
        let prism = extrude(&solids, max_depth + 2.0).translate(Vec3::new(
            0.0,
            0.0,
            wall_top_z - max_depth - 1.0,
        ));
        // where the walls cut between grid points, put the edge back on the floor itself; then
        // drop the points closer together than an STL can tell apart
        return Some(
            prism
                .intersection(&floor.slab(wall_top_z))
                .warp(|v| {
                    if v.z < wall_top_z - 1e-6 {
                        v.z = wall_top_z - floor.depth(v.x, v.y);
                    }
                })
                .simplify(0.01),
        );
    }

    let depth = resolve_pocket_depth(p.depth_override, None, spec.cutout_depth, max_depth);
    Some(extrude(&solids, depth).translate(Vec3::new(0.0, 0.0, wall_top_z - depth)))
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
