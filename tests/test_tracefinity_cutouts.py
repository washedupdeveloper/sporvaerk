"""The three cutouts (pill, rounded square, sphere) and the one cutout depth.

Proves the M18 patch at each layer: schema, the rounded-square cutter and chamfer,
the ball dish reaching the resolved cutout depth (capped at its diameter), the
rotation direction matching the editor, and a bin generated with all three.
"""

from __future__ import annotations

import math
from pathlib import Path

import pytest
from pydantic import ValidationError

from app.models.schemas import BinParams, FingerHole, GenerateRequest
from app.services.polygon_scaler import ScaledFingerHole, ScaledPolygon
from app.services.stl_generator_manifold import (
    SPHERE_RIM_MARGIN_MM,
    ManifoldSTLGenerator,
    _make_finger_hole_chamfers,
    _make_finger_holes,
    _rounded_square_radius,
)


def _hole(shape: str, radius: float = 10.0, width: float | None = None, height: float | None = None,
          rotation: float = 0.0, x: float = 42.0, y: float = 42.0, id: str = "fh1",
          corner_radius: float | None = None) -> ScaledFingerHole:
    return ScaledFingerHole(
        id=id, x_mm=x, y_mm=y, radius_mm=radius, shape=shape,
        width_mm=width, height_mm=height, rotation=rotation, corner_radius=corner_radius,
    )


def _poly(holes: list[ScaledFingerHole]) -> ScaledPolygon:
    return ScaledPolygon(id="p1", points_mm=[(17, 17), (67, 17), (67, 67), (17, 67)], label="test", finger_holes=holes)


def _config(depth: float = 10.0, chamfer: float = 0.0) -> BinParams:
    return BinParams(cutout_depth=depth, cutout_chamfer=chamfer)


def _cutters(holes: list[ScaledFingerHole], depth: float, wall_top: float = 30.0):
    return _make_finger_holes([_poly(holes)], _config(depth), wall_top_z=wall_top, max_depth=depth, offset_x=0.0, offset_y=0.0)


def _chamfer_extent(holes: list[ScaledFingerHole], depth: float, wall_top: float = 30.0) -> float:
    cfg = _config(depth, 1.0)
    chamfer = _make_finger_hole_chamfers([_poly(holes)], cfg, wall_top_z=wall_top, chamfer_size=1.0,
                                         max_depth=depth, offset_x=0.0, offset_y=0.0)
    bb = chamfer.bounding_box()
    return bb[3] - bb[0]


def test_schema_accepts_a_rounded_square_and_still_refuses_unknown():
    fh = FingerHole(id="fh1", x=1.0, y=2.0, radius=10.0, shape="rounded_square", width=20.0, height=20.0,
                    corner_radius=6.0)
    assert fh.shape == "rounded_square"
    assert fh.corner_radius == 6.0
    with pytest.raises(ValidationError):
        FingerHole(id="fh1", x=0.0, y=0.0, radius=10.0, shape="pill")


def test_rounded_square_corner_radius_is_a_fifth_of_the_short_side():
    assert _rounded_square_radius(20.0, 20.0) == pytest.approx(4.0)
    assert _rounded_square_radius(40.0, 20.0) == pytest.approx(4.0)


def test_rounded_square_cutter_has_the_extents_a_flat_floor_and_round_corners():
    wall_top = 30.0
    cutter = _cutters([_hole("rounded_square", width=20.0, height=20.0)], 10.0, wall_top)
    assert cutter is not None
    bb = cutter.bounding_box()
    assert bb[3] - bb[0] == pytest.approx(20.0, abs=0.05)
    assert bb[4] - bb[1] == pytest.approx(20.0, abs=0.05)
    # flat floor at the cutout depth, like the other full-depth shapes
    assert bb[2] == pytest.approx(wall_top - 10.0, abs=0.05)
    area = 20.0 * 20.0 - (4.0 - math.pi) * _rounded_square_radius(20.0, 20.0) ** 2
    assert cutter.volume() == pytest.approx(area * 10.01, rel=0.01)
    # the sharp bounding-box corner is not part of the cutter: the corner is rounded
    verts = [(float(v[0]), float(v[1])) for v in cutter.to_mesh().vert_properties]
    corner = (42.0 + 10.0, -(42.0 + 10.0))  # hole at (42, 42) -> stl y is flipped
    assert not any(abs(x - corner[0]) < 0.2 and abs(y - corner[1]) < 0.2 for x, y in verts)


def test_rounded_square_corner_radius_is_parametric():
    # a 20 x 20 rounded square with 10 mm corners is a circle of radius 10
    cutter = _cutters([_hole("rounded_square", width=20.0, height=20.0, corner_radius=10.0)], 10.0)
    assert cutter.volume() == pytest.approx(math.pi * 10.0 ** 2 * 10.01, rel=0.01)
    # corner 0 is a square again
    cutter = _cutters([_hole("rounded_square", width=20.0, height=20.0, corner_radius=0.0)], 10.0)
    assert cutter.volume() == pytest.approx(20.0 * 20.0 * 10.01, rel=0.01)


def test_rounded_square_corner_radius_is_clamped_to_half_the_short_side():
    assert _rounded_square_radius(20.0, 20.0, 40.0) == pytest.approx(10.0)
    assert _rounded_square_radius(20.0, 20.0, -3.0) == 0.0
    assert _rounded_square_radius(40.0, 20.0, 25.0) == pytest.approx(10.0)


def test_rounded_square_rotates_quarter_turn_like_a_rectangle():
    cutter = _cutters([_hole("rounded_square", width=40.0, height=20.0, rotation=90.0)], 10.0)
    bb = cutter.bounding_box()
    assert bb[3] - bb[0] == pytest.approx(20.0, abs=0.05)
    assert bb[4] - bb[1] == pytest.approx(40.0, abs=0.05)


def test_rounded_square_chamfer_is_built():
    assert _chamfer_extent([_hole("rounded_square", width=20.0, height=20.0)], 10.0) == pytest.approx(22.0, abs=0.3)


def test_sphere_dish_reaches_the_cutout_depth():
    wall_top = 30.0
    radius, depth = 15.0, 20.0
    cutter = _cutters([_hole("circle", radius=radius)], depth, wall_top)
    bb = cutter.bounding_box()
    # the ball is lowered so its bowl bottoms out on the pocket floor
    assert bb[2] == pytest.approx(wall_top - depth, abs=0.05)
    # the ball centre sits depth - radius below the surface: top of the cut is depth - 2r above the floor
    assert bb[5] - bb[2] == pytest.approx(2 * radius, abs=0.05)
    # the chamfer ring is sized to the narrowed rim, not to the ball equator
    rim = math.sqrt(radius * radius - (depth - radius) ** 2)
    assert _chamfer_extent([_hole("circle", radius=radius)], depth, wall_top) == pytest.approx(2 * rim + 2.0, abs=0.05)


def test_sphere_shallow_dish_still_bottoms_out_on_the_floor():
    wall_top = 30.0
    radius, depth = 15.0, 5.0
    cutter = _cutters([_hole("circle", radius=radius)], depth, wall_top)
    assert cutter.bounding_box()[2] == pytest.approx(wall_top - depth, abs=0.05)
    rim = math.sqrt(radius * radius - (depth - radius) ** 2)
    assert _chamfer_extent([_hole("circle", radius=radius)], depth, wall_top) == pytest.approx(2 * rim + 2.0, abs=0.05)


def test_sphere_dish_is_capped_at_its_diameter():
    wall_top = 30.0
    radius, depth = 5.0, 20.0  # the bin is far deeper than the ball's diameter
    cutter = _cutters([_hole("circle", radius=radius)], depth, wall_top)
    assert cutter.bounding_box()[2] == pytest.approx(wall_top - (2 * radius - SPHERE_RIM_MARGIN_MM), abs=0.05)


def test_cutout_rotation_follows_the_editor_direction():
    # the editor draws rotate(+deg) clockwise on a y-down canvas; the stl mirrors y,
    # so the cut must be rotated by -deg there. 40x10 at +30: the +x extreme sits
    # below the axis on the canvas, i.e. at negative stl y.
    cutter = _cutters([_hole("rectangle", radius=20.0, width=40.0, height=10.0, rotation=30.0)], 10.0)
    verts = [(float(v[0]) - 42.0, float(v[1]) + 42.0) for v in cutter.to_mesh().vert_properties]
    max_x = max(verts, key=lambda v: v[0])
    a = math.radians(30)
    assert max_x[0] == pytest.approx(20.0 * math.cos(a) + 5.0 * math.sin(a), abs=0.05)
    assert max_x[1] == pytest.approx(5.0 * math.cos(a) - 20.0 * math.sin(a), abs=0.05)


def test_bin_with_the_three_cutouts_is_watertight(tmp_path: Path):
    gen = ManifoldSTLGenerator()
    cfg = GenerateRequest(grid_x=2, grid_y=2, height_units=4, magnets=False, stacking_lip=False, bed_size=0, cutout_depth=10.0)
    holes = [
        _hole("stadium", radius=10.0, width=30.0, height=16.0, x=30.0, y=30.0, id="fh1"),
        _hole("rounded_square", radius=7.0, width=14.0, height=14.0, x=55.0, y=30.0, id="fh2"),
        _hole("circle", radius=6.0, x=42.0, y=52.0, id="fh3"),
    ]
    with_cutouts, _ = gen.generate_bin([_poly(holes)], cfg, str(tmp_path / "with.stl"))
    without_cutouts, _ = gen.generate_bin([_poly([])], cfg, str(tmp_path / "without.stl"))
    assert with_cutouts.volume() > 0
    assert with_cutouts.volume() < without_cutouts.volume()
    assert (tmp_path / "with.stl").stat().st_size > 1000
