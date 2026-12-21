"""Bin-level finger channels: a slot cut across several pockets, stored on the bin."""
import pytest

from app.models.schemas import BinModel, BinUpdateRequest, FingerHole, GenerateRequest
from app.services.stl_generator_manifold import _make_finger_channels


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
        config = GenerateRequest(cutout_depth=12.0, channels=[_channel()])
        cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=0.0, offset_y=0.0)
        assert cutter is not None
        bb = cutter.bounding_box()
        # the stadium is extruded pocket_depth + 0.01 from wall_top_z - pocket_depth
        assert 12.0 < bb[5] - bb[2] < 12.1
        assert abs(bb[2] - 18.0) < 1e-6

    def test_channel_has_the_stadium_extents_and_sits_in_bin_space(self):
        # bin 3 x 2 units = 126 x 84 mm, centred: offset (-63, -42); y flips in the cutter frame
        config = GenerateRequest(cutout_depth=12.0, channels=[_channel(x=42.0, y=21.0)])
        cutter = _make_finger_channels(config, wall_top_z=30.0, max_depth=12.0, offset_x=-63.0, offset_y=-42.0)
        assert cutter is not None
        bb = cutter.bounding_box()
        assert (bb[3] - bb[0]) == pytest.approx(60.0, abs=0.1)
        assert (bb[4] - bb[1]) == pytest.approx(26.0, abs=0.1)
        assert abs((bb[0] + bb[3]) / 2 - (42.0 - 63.0)) < 0.01
        assert abs((bb[1] + bb[4]) / 2 - (-(21.0 - 42.0))) < 0.01

    def test_channel_depth_override(self):
        config = GenerateRequest(cutout_depth=12.0, channels=[_channel(depth_override=6.0)])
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
