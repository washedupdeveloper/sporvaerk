"""Bin-level finger channels: a slot cut across several pockets, stored on the bin."""
import pytest

from app.models.schemas import BinModel, BinUpdateRequest, FingerHole, GenerateRequest
from app.services.polygon_scaler import ScaledPolygon
from app.services.stl_generator_manifold import (
    ManifoldSTLGenerator,
    _channel_carrier,
    _make_finger_channels,
    _make_finger_hole_chamfers,
    _make_polygon_cutouts,
)


def _channel(**kw):
    base = dict(
        id="c1", x=42.0, y=21.0, radius=13.0, width=60.0, height=26.0,
        rotation=0.0, shape="stadium",
    )
    base.update(kw)
    return FingerHole(**base)


class TestFingerChannels:
    def test_no_channels_returns_none(self):
        config = GenerateRequest(cutout_depth=12.0)
        cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=0.0, offset_y=0.0)
        assert cutter is None

    def test_channel_cuts_at_the_cutout_depth(self):
        config = GenerateRequest(cutout_depth=12.0, grid_x=4, grid_y=4, channels=[_channel()])
        cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=0.0, offset_y=0.0)
        assert cutter is not None
        bb = cutter.bounding_box()
        # the stadium is extruded pocket_depth + 0.01 from wall_top_z - pocket_depth
        assert 12.0 < bb[5] - bb[2] < 12.1
        assert abs(bb[2] - 18.0) < 1e-6

    def test_channel_has_the_stadium_extents_and_sits_in_bin_space(self):
        # bin 3 x 2 units = 126 x 84 mm, centred: offset (-63, -42); y flips in the cutter frame
        config = GenerateRequest(cutout_depth=12.0, grid_x=3, grid_y=2, channels=[_channel(x=42.0, y=21.0)])
        cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=-63.0, offset_y=-42.0)
        assert cutter is not None
        bb = cutter.bounding_box()
        assert (bb[3] - bb[0]) == pytest.approx(60.0, abs=0.1)
        assert (bb[4] - bb[1]) == pytest.approx(26.0, abs=0.1)
        assert abs((bb[0] + bb[3]) / 2 - (42.0 - 63.0)) < 0.01
        assert abs((bb[1] + bb[4]) / 2 - (-(21.0 - 42.0))) < 0.01

    def test_channel_depth_override(self):
        config = GenerateRequest(cutout_depth=12.0, grid_x=4, grid_y=4, channels=[_channel(depth_override=6.0)])
        cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=0.0, offset_y=0.0)
        bb = cutter.bounding_box()
        assert 6.0 < bb[5] - bb[2] < 6.1

    def test_bin_request_and_generate_request_carry_channels(self):
        ch = _channel()
        b = BinModel(id="b1", channels=[ch])
        dumped = b.model_dump()
        assert dumped["channels"][0]["id"] == "c1"
        assert BinModel(**dumped).channels[0].width == 60.0
        assert BinUpdateRequest(channels=[ch]).channels[0].shape == "stadium"
        assert GenerateRequest(channels=[ch]).channels[0].id == "c1"


def test_channel_and_pocket_cut_from_the_same_top_to_the_same_floor():
    # a 12 mm pocket and a 12 mm channel at wall top 30 both span z 18..30.01 and overlap in
    # plan (the channel crosses the pocket), so the union cuts one slot across both
    req = GenerateRequest(cutout_depth=12.0, channels=[_channel(x=42.0, y=21.0)], grid_x=3, grid_y=2)
    poly = ScaledPolygon(
        "p1",
        [(20.0, 10.0), (80.0, 10.0), (80.0, 60.0), (20.0, 60.0)],
        "tool",
    )
    pockets = _make_polygon_cutouts([poly], req, wall_top_z=30.0, max_depth=12.0, offset_x=-63.0, offset_y=-42.0)
    channel = _make_finger_channels(req, wall_top_z=30.0, max_depth=12.0, offset_x=-63.0, offset_y=-42.0)
    assert pockets is not None and channel is not None
    pb = pockets.bounding_box()
    cb = channel.bounding_box()
    assert abs(pb[2] - cb[2]) < 1e-6, (pb[2], cb[2])
    assert abs(pb[5] - cb[5]) < 1e-6, (pb[5], cb[5])
    overlap_x = min(pb[3], cb[3]) - max(pb[0], cb[0])
    overlap_y = min(pb[4], cb[4]) - max(pb[1], cb[1])
    assert overlap_x > 1.0 and overlap_y > 1.0, (overlap_x, overlap_y)


def test_channel_top_edge_is_chamfered_like_a_finger_hole():
    cfg = GenerateRequest(cutout_depth=12.0, cutout_chamfer=2.0, channels=[_channel()])
    carrier = _channel_carrier(cfg)
    assert carrier is not None
    chamfer = _make_finger_hole_chamfers(
        [carrier], cfg, wall_top_z=30.0, chamfer_size=2.0, max_depth=20.0, offset_x=0.0, offset_y=0.0
    )
    assert chamfer is not None
    bb = chamfer.bounding_box()
    assert (bb[3] - bb[0]) == pytest.approx(64.0, abs=0.4)
    assert (bb[4] - bb[1]) == pytest.approx(30.0, abs=0.4)
    assert bb[2] == pytest.approx(28.0, abs=0.01)
    assert bb[5] == pytest.approx(30.01, abs=0.02)


def test_channel_chamfer_is_clamped_to_the_channel_depth():
    # a 4 mm override resolves to the 5 mm minimum pocket -> eff chamfer = min(5, 5 - 1) = 4 mm
    cfg = GenerateRequest(cutout_depth=12.0, cutout_chamfer=5.0, channels=[_channel(depth_override=4.0)])
    chamfer = _make_finger_hole_chamfers(
        [_channel_carrier(cfg)], cfg, wall_top_z=30.0, chamfer_size=5.0, max_depth=20.0, offset_x=0.0, offset_y=0.0
    )
    assert chamfer is not None
    bb = chamfer.bounding_box()
    assert (bb[5] - bb[2]) == pytest.approx(4.01, abs=0.05)
    assert (bb[3] - bb[0]) == pytest.approx(68.0, abs=0.5)


def test_bin_generation_chamfers_the_channel(tmp_path):
    gen = ManifoldSTLGenerator()
    # the pocket and the channel do not overlap, so the whole channel rim is a material edge
    poly = ScaledPolygon("p1", [(8.0, 8.0), (40.0, 8.0), (40.0, 40.0), (8.0, 40.0)], "test")
    base = dict(grid_x=2, grid_y=2, height_units=4, magnets=False, stacking_lip=False, bed_size=0, cutout_depth=12.0)
    ch = [_channel(x=47.0, y=60.0, width=52.0)]
    a, _ = gen.generate_bin([poly], GenerateRequest(**base), str(tmp_path / "a.stl"))
    b, _ = gen.generate_bin([poly], GenerateRequest(**base, channels=ch), str(tmp_path / "b.stl"))
    c, _ = gen.generate_bin([poly], GenerateRequest(**base, cutout_chamfer=2.0), str(tmp_path / "c.stl"))
    d, _ = gen.generate_bin([poly], GenerateRequest(**base, cutout_chamfer=2.0, channels=ch), str(tmp_path / "d.stl"))
    tool_chamfer = a.volume() - c.volume()
    channel_chamfer = (b.volume() - d.volume()) - tool_chamfer
    assert tool_chamfer > 0.0
    assert channel_chamfer > 100.0

def test_a_channel_crossing_the_wall_is_clipped_to_the_interior():
    # 60 x 26 channel centred at x = 2 in a 3 x 2 bin: it would span -28..32 mm and tear the
    # left wall. the cutter is clipped to the interior: half-width (126 - 0.5)/2 - 2.6 = 60.15
    config = GenerateRequest(cutout_depth=12.0, grid_x=3, grid_y=2, channels=[_channel(x=2.0, y=21.0)])
    cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=-63.0, offset_y=-42.0)
    assert cutter is not None
    bb = cutter.bounding_box()
    assert bb[0] == pytest.approx(-60.15, abs=0.05)
    assert bb[3] == pytest.approx(32.0 - 63.0, abs=0.1)  # the inboard end is untouched
    assert (bb[4] - bb[1]) == pytest.approx(26.0, abs=0.1)


def test_a_channel_crossing_the_wall_leaves_the_wall_standing(tmp_path):
    # 2 x 2 bin, no lip, no magnets, no chamfer: the channel at x = 2 would span -28..32 mm.
    # only what lies inside the interior is cut, so the removed volume is the clipped area x depth
    from shapely.affinity import translate as _translate
    from shapely.geometry import Polygon as _SPoly

    from app.services.stl_generator_manifold import _interior_clip_rect, _stadium_profile_pts

    gen = ManifoldSTLGenerator()
    base = dict(grid_x=2, grid_y=2, height_units=4, magnets=False, stacking_lip=False, bed_size=0, cutout_depth=12.0)
    ch = [_channel(x=2.0, y=21.0)]
    plain, _ = gen.generate_bin([], GenerateRequest(**base), str(tmp_path / "plain.stl"))
    cut, _ = gen.generate_bin([], GenerateRequest(**base, channels=ch), str(tmp_path / "cut.stl"))
    cfg = GenerateRequest(**base, channels=ch)
    # bin space -> cutter space: offset (-42, -42), y flipped
    stadium = _translate(_SPoly(list(map(tuple, _stadium_profile_pts(60.0, 26.0)))), xoff=2.0 - 42.0, yoff=-(21.0 - 42.0))
    interior = _interior_clip_rect(cfg)
    expected = stadium.intersection(interior).area * 12.0
    removed = plain.volume() - cut.volume()
    assert removed == pytest.approx(expected, rel=0.02)
    # an unclipped cut would have removed the whole stadium: the wall keeps the difference
    assert stadium.area * 12.0 - removed > 1000.0
