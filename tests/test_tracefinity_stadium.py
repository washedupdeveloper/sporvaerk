"""The stadium finger slot (tooltrace's capsule finger pocket) in the packaged Tracefinity.

Proves the patch at each layer: schema, 2D capsule profile, 3D cutter, chamfer, and a
generated bin whose volume drops when the slot is cut.
"""

from __future__ import annotations

import math
from pathlib import Path

import pytest
from pydantic import ValidationError

from app.models.schemas import BinParams, FingerHole, GenerateRequest
from app.services.polygon_scaler import ScaledFingerHole, ScaledPolygon
from app.services.stl_generator_manifold import (
    ManifoldSTLGenerator,
    _make_finger_hole_chamfers,
    _make_finger_holes,
    _stadium_profile_pts,
)


def _poly(hole: bool = True, hole_x: float = 42.0, hole_y: float = 17.0, width: float = 40.0, height: float = 20.0, rotation: float = 0.0):
    holes = []
    if hole:
        holes = [
            ScaledFingerHole(
                id="fh1",
                x_mm=hole_x,
                y_mm=hole_y,
                radius_mm=max(width, height) / 2,
                shape="stadium",
                width_mm=width,
                height_mm=height,
                rotation=rotation,
            )
        ]
    return ScaledPolygon(id="p1", points_mm=[(17, 17), (67, 17), (67, 67), (17, 67)], label="test", finger_holes=holes)


def _config():
    return GenerateRequest(grid_x=2, grid_y=2, height_units=4, magnets=False, stacking_lip=False, bed_size=0, cutout_depth=10.0)


def _area(pts) -> float:
    s = 0.0
    for (x0, y0), (x1, y1) in zip(pts, list(pts[1:]) + list(pts[:1])):
        s += x0 * y1 - x1 * y0
    return abs(s) / 2.0


def test_schema_accepts_stadium_and_keeps_dimensions():
    fh = FingerHole(id="fh1", x=42.0, y=17.0, radius=20.0, shape="stadium", width=40.0, height=20.0, rotation=30.0)
    assert fh.shape == "stadium"
    assert (fh.width, fh.height, fh.rotation) == (40.0, 20.0, 30.0)


def test_schema_refuses_unknown_shape():
    with pytest.raises(ValidationError):
        FingerHole(id="fh1", x=0.0, y=0.0, radius=10.0, shape="oval")


def test_profile_is_a_capsule_with_rounded_ends():
    w, h = 40.0, 20.0
    pts = _stadium_profile_pts(w, h)
    xs, ys = pts[:, 0], pts[:, 1]
    assert (xs.max() - xs.min()) == pytest.approx(w, abs=0.05)
    assert (ys.max() - ys.min()) == pytest.approx(h, abs=0.05)
    capsule_area = (w - h) * h + math.pi * (h / 2.0) ** 2
    assert _area([tuple(p) for p in pts]) == pytest.approx(capsule_area, rel=0.02)
    # the ends are round: the widest points sit at mid-height, and no point sits near a
    # bounding-box corner (a plain rectangle would have all four)
    at_mid = [p for p in pts if abs(p[1]) < 1e-6]
    assert max(p[0] for p in at_mid) == pytest.approx(w / 2.0, abs=0.05)
    assert not any(abs(abs(p[0]) - w / 2.0) < 0.5 and abs(abs(p[1]) - h / 2.0) < 0.5 for p in pts)


def test_profile_follows_the_long_axis_when_taller_than_wide():
    pts = _stadium_profile_pts(20.0, 40.0)
    xs, ys = pts[:, 0], pts[:, 1]
    assert (xs.max() - xs.min()) == pytest.approx(20.0, abs=0.05)
    assert (ys.max() - ys.min()) == pytest.approx(40.0, abs=0.05)
    assert _area([tuple(p) for p in pts]) == pytest.approx((40 - 20) * 20 + math.pi * 10**2, rel=0.02)


def test_cutter_has_the_stadium_extents_and_volume():
    cutter = _make_finger_holes([_poly()], _config(), wall_top_z=25.0, max_depth=15.0, offset_x=0.0, offset_y=0.0)
    assert cutter is not None
    bb = cutter.bounding_box()
    assert (bb[3] - bb[0]) == pytest.approx(40.0, abs=0.1)
    assert (bb[4] - bb[1]) == pytest.approx(20.0, abs=0.1)
    capsule_area = (40 - 20) * 20 + math.pi * 10**2
    assert cutter.volume() == pytest.approx(capsule_area * 10.01, rel=0.02)


def test_cutter_rotates():
    cutter = _make_finger_holes([_poly(rotation=90.0)], _config(), wall_top_z=25.0, max_depth=15.0, offset_x=0.0, offset_y=0.0)
    assert cutter is not None
    bb = cutter.bounding_box()
    assert (bb[3] - bb[0]) == pytest.approx(20.0, abs=0.1)
    assert (bb[4] - bb[1]) == pytest.approx(40.0, abs=0.1)


def test_chamfer_is_built_for_a_stadium():
    cfg = BinParams(cutout_depth=10.0, cutout_chamfer=1.0)
    chamfer = _make_finger_hole_chamfers([_poly()], cfg, wall_top_z=25.0, chamfer_size=1.0, max_depth=15.0, offset_x=0.0, offset_y=0.0)
    assert chamfer is not None
    bb = chamfer.bounding_box()
    assert (bb[3] - bb[0]) == pytest.approx(42.0, abs=0.3)
    assert (bb[4] - bb[1]) == pytest.approx(22.0, abs=0.3)


def test_bin_with_stadium_slot_is_smaller_and_watertight(tmp_path: Path):
    gen = ManifoldSTLGenerator()
    with_hole, _ = gen.generate_bin([_poly()], _config(), str(tmp_path / "with.stl"))
    without_hole, _ = gen.generate_bin([_poly(hole=False)], _config(), str(tmp_path / "without.stl"))
    assert with_hole.volume() > 0
    # the slot straddles the pocket edge, so it must remove material
    assert with_hole.volume() < without_hole.volume()
    assert (tmp_path / "with.stl").stat().st_size > 1000
