"""Thickness from a side profile: rounded-up tenths, the silhouette extremes, the tool record."""
import math

import pytest
from pydantic import ValidationError

from app.models.schemas import (
    BinModel,
    GenerateRequest,
    PlacedTool,
    ScaleReference,
    Session,
    ThicknessRequest,
    Tool,
    ToolSummary,
)
from app.services.bin_service import sync_placed_tools
from app.services.polygon_scaler import ScaledPolygon
from app.services.stl_generator_manifold import _make_polygon_cutouts
from app.services.thickness import (
    MIN_THICKNESS_MM,
    effective_depth_override,
    profile_extremes,
    round_up_tenth,
    thickness_mm,
)


def test_round_up_tenth_only_moves_up():
    assert round_up_tenth(12.31) == 12.4
    assert round_up_tenth(12.3) == 12.3  # exact tenths stay put
    assert round_up_tenth(9.50) == 9.5
    assert round_up_tenth(0.01) == 0.1
    assert round_up_tenth(2.999) == 3.0


def test_thickness_is_the_pair_span_times_the_scale():
    # 76 px at 0.125 mm/px = 9.5 mm
    assert thickness_mm((0.0, 0.0), (0.0, 76.0), 0.125) == 9.5
    # diagonal pair, 3-4-5
    assert thickness_mm((10.0, 10.0), (13.0, 14.0), 0.2) == 1.0


def test_thickness_rounds_up_to_the_next_tenth():
    # 74 px * 0.125 = 9.25 -> 9.3 (up, not to nearest)
    assert thickness_mm((0.0, 0.0), (0.0, 74.0), 0.125) == 9.3


def test_thickness_refuses_degenerate_or_absurd_spans():
    with pytest.raises(ValueError, match="outside"):
        thickness_mm((5.0, 5.0), (5.0, 5.0), 0.1)
    with pytest.raises(ValueError, match="outside"):
        thickness_mm((0.0, 0.0), (0.0, 5000.0), 0.1)
    with pytest.raises(ValueError, match="positive"):
        thickness_mm((0.0, 0.0), (0.0, 50.0), 0.0)


def _profile(px_per_mm: float = 10.0, angle_deg: float = 0.0):
    """A side silhouette: 60 mm long, 5 mm shaft, 9.5 mm head at the right end."""
    pts = [
        (0.0, 95.0), (0.0, 45.0), (560.0, 45.0), (560.0, 0.0), (600.0, 0.0), (600.0, 95.0),
    ]
    pts = [(x * px_per_mm / 10.0, y * px_per_mm / 10.0) for x, y in pts]
    if angle_deg:
        a = math.radians(angle_deg)
        pts = [(x * math.cos(a) - y * math.sin(a), x * math.sin(a) + y * math.cos(a)) for x, y in pts]
    return pts


def test_profile_extremes_span_the_thickest_column():
    p1, p2 = profile_extremes(_profile())
    span = math.hypot(p2[0] - p1[0], p2[1] - p1[1])
    assert span == pytest.approx(95.0, abs=0.5)
    assert thickness_mm(p1, p2, 0.1) == 9.5
    # p1 sits on the head's top edge, p2 on the surface below it
    assert p1[1] == pytest.approx(0.0, abs=0.5)
    assert p2[1] == pytest.approx(95.0, abs=0.5)
    assert p1[0] > 550.0


def test_profile_extremes_follow_a_tilted_silhouette():
    p1, p2 = profile_extremes(_profile(angle_deg=18.0))
    span = math.hypot(p2[0] - p1[0], p2[1] - p1[1])
    assert span == pytest.approx(95.0, abs=1.5)


def test_profile_extremes_need_a_silhouette():
    with pytest.raises(ValueError):
        profile_extremes([(0.0, 0.0), (10.0, 10.0)])
    with pytest.raises(ValueError):
        profile_extremes([(0.0, 0.0), (10.0, 10.0), (20.0, 20.0)])  # collinear


def test_a_session_carries_its_kind():
    assert Session(id="s1").kind == "top"
    side = Session(id="s2", kind="side")
    assert side.model_dump()["kind"] == "side"


def test_a_tool_keeps_the_thickness_and_its_source():
    ref = ScaleReference(p1={"x": 150.0, "y": 245.0}, p2={"x": 750.0, "y": 245.0}, length_mm=60.0)
    tool = Tool(
        id="t1",
        name="spanner",
        points=[{"x": 0.0, "y": 0.0}, {"x": 10.0, "y": 0.0}, {"x": 10.0, "y": 10.0}],
        thickness_mm=9.5,
        thickness_measurement={
            "session_id": "side-1", "reference": ref, "scale_factor": 0.1,
            "p1": {"x": 600.0, "y": 150.0}, "p2": {"x": 600.0, "y": 245.0},
        },
    )
    dumped = tool.model_dump()
    assert dumped["thickness_mm"] == 9.5
    assert dumped["thickness_measurement"]["session_id"] == "side-1"
    assert dumped["thickness_measurement"]["reference"]["length_mm"] == 60.0
    back = Tool(**dumped)
    assert back.thickness_measurement.p1.y == 150.0
    assert ToolSummary(id="t1", name="spanner", created_at=None, point_count=3).thickness_mm is None


def test_thickness_request_needs_two_points():
    ok = ThicknessRequest(session_id="s", p1={"x": 0.0, "y": 0.0}, p2={"x": 0.0, "y": 1.0})
    assert ok.p2.y == 1.0
    with pytest.raises(ValidationError):
        ThicknessRequest(session_id="s", p1={"x": 0.0, "y": 0.0})


def test_minimum_thickness_constant():
    assert MIN_THICKNESS_MM == 0.1


def test_effective_depth_override_prefers_the_override_then_the_thickness():
    assert effective_depth_override(None, 9.5) == 9.5
    assert effective_depth_override(12.0, 9.5) == 12.0
    assert effective_depth_override(None, None) is None


def test_a_bin_pocket_is_cut_to_the_measured_thickness_unless_overridden():
    # a 9.5 mm tool in a bin whose cutout depth is 20 mm: the pocket is 9.5 mm deep, not 20
    cfg = GenerateRequest(cutout_depth=20.0)
    wall_top, max_depth = 28.0, 21.0
    square = [(17.0, 17.0), (67.0, 17.0), (67.0, 67.0), (17.0, 67.0)]
    measured = ScaledPolygon(
        "p1", square, "t", depth_override=effective_depth_override(None, 9.5)
    )
    cutters = _make_polygon_cutouts(
        [measured], cfg, wall_top_z=wall_top, max_depth=max_depth, offset_x=0.0, offset_y=0.0
    )
    assert cutters is not None
    assert cutters.bounding_box()[2] == pytest.approx(wall_top - 9.5, abs=0.05)

    plain = ScaledPolygon("p1", square, "t", depth_override=effective_depth_override(None, None))
    cutters = _make_polygon_cutouts(
        [plain], cfg, wall_top_z=wall_top, max_depth=max_depth, offset_x=0.0, offset_y=0.0
    )
    assert cutters.bounding_box()[2] == pytest.approx(wall_top - 20.0, abs=0.05)


def test_sync_carries_the_tool_thickness_to_the_placement():
    tool = Tool(
        id="t1",
        name="spanner",
        points=[
            {"x": -10.0, "y": -5.0}, {"x": 10.0, "y": -5.0},
            {"x": 10.0, "y": 5.0}, {"x": -10.0, "y": 5.0},
        ],
        thickness_mm=9.5,
    )
    placed = PlacedTool(id="p1", tool_id="t1", name="spanner", points=list(tool.points))
    bin_data = BinModel(id="b1", placed_tools=[placed])

    assert sync_placed_tools(bin_data, {"t1": tool}) is True
    assert bin_data.placed_tools[0].thickness_mm == 9.5
    assert sync_placed_tools(bin_data, {"t1": tool}) is False
    assert "thickness_mm" in bin_data.placed_tools[0].model_dump()
