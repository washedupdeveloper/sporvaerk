"""sporvaerk core helpers: one outline for the flat finger-hole shapes, shared by cutter and chamfer."""
import math

from app.models.schemas import GenerateRequest
from app.services.polygon_scaler import ScaledFingerHole, ScaledPolygon
from app.services.stl_generator_manifold import (
    _hole_outline_cs,
    _make_finger_hole_chamfers,
    _make_finger_holes,
)


def _fh(shape: str, rotation: float = 30.0):
    return ScaledFingerHole(
        id="fh", x_mm=42.0, y_mm=42.0, radius_mm=8.0, shape=shape,
        width_mm=40.0, height_mm=20.0, rotation=rotation,
    )


def test_the_outline_helper_knows_every_flat_shape_and_no_round_one():
    for shape in ("square", "rectangle", "filleted_rectangle", "stadium", "rounded_square"):
        cs = _hole_outline_cs(_fh(shape))
        assert cs is not None and cs.area() > 0, shape
    for shape in ("circle", "cylinder"):
        assert _hole_outline_cs(_fh(shape)) is None, shape


def test_the_outline_is_centred_and_follows_the_rotation():
    cs = _hole_outline_cs(_fh("rectangle", rotation=0.0))
    b = cs.bounds()
    assert (b[0] + b[2]) / 2 == 0 or math.isclose((b[0] + b[2]) / 2, 0.0, abs_tol=1e-6)
    assert math.isclose((b[1] + b[3]) / 2, 0.0, abs_tol=1e-6)
    assert math.isclose(b[2] - b[0], 40.0, abs_tol=0.05)
    assert math.isclose(b[3] - b[1], 20.0, abs_tol=0.05)
    turned = _hole_outline_cs(_fh("rectangle", rotation=90.0)).bounds()
    assert math.isclose(turned[2] - turned[0], 20.0, abs_tol=0.05)
    assert math.isclose(turned[3] - turned[1], 40.0, abs_tol=0.05)


def test_cutter_and_chamfer_agree_on_the_outline_extents():
    # the pocket and its top-edge chamfer come from the same outline: the chamfer is the
    # outline offset by the chamfer width, nothing else
    poly = ScaledPolygon(
        id="p1", points_mm=[(17, 17), (67, 17), (67, 67), (17, 67)], label="t",
        finger_holes=[_fh("stadium", rotation=0.0)],
    )
    cfg = GenerateRequest(cutout_depth=12.0)
    cutters = _make_finger_holes([poly], cfg, wall_top_z=28.0, max_depth=21.0, offset_x=0.0, offset_y=0.0)
    chamfers = _make_finger_hole_chamfers(
        [poly], cfg, wall_top_z=28.0, chamfer_size=2.0, max_depth=21.0, offset_x=0.0, offset_y=0.0
    )
    assert cutters is not None and chamfers is not None
    cb, hb = cutters.bounding_box(), chamfers.bounding_box()
    # the cutter is 40 x 20; the chamfer flares 2 mm on every side at the wall top
    assert math.isclose(cb[3] - cb[0], 40.0, abs_tol=0.1)
    assert math.isclose(cb[4] - cb[1], 20.0, abs_tol=0.1)
    assert math.isclose(hb[3] - hb[0], 44.0, abs_tol=0.3)
    assert math.isclose(hb[4] - hb[1], 24.0, abs_tol=0.3)
