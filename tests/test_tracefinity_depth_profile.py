"""The depth field: a tool's thickness along an axis, and the pocket it cuts.

M63. A screwdriver is 33 mm at the handle and 13 mm at the bit holder; one flat pocket leaves
air under the thin end. The thickness becomes a profile along an axis (stored, not assumed),
the pocket floor follows it (depth(u) = (t_max + t(u)) / 2), and the bands snap to a step so a
foam knife's passes or a printer's layers can cut them.
"""
from __future__ import annotations

import math

import pytest

from app.models.schemas import (
    BinModel,
    GenerateRequest,
    PlacedTool,
    Session,
    ThicknessProfile,
    ThicknessProfileRequest,
    ThicknessStation,
    Tool,
)
from app.services.bin_service import sync_placed_tools
from app.services.polygon_scaler import ScaledPolygon
from app.services.stl_generator_manifold import _make_polygon_cutouts
from app.services.thickness import (
    depth_bands,
    extent_along,
    generation_profile,
    merge_bands,
    profile_stations,
    quantise_depth_up,
    silhouette_axis,
    silhouette_stations,
    tool_axis,
)

PX_PER_MM = 10.0


def _side_silhouette(thick_at, length_mm=120.0, angle_deg=0.0, px_per_mm=PX_PER_MM):
    """A side silhouette whose half-thickness at each of 4 quarters is thick_at[i] mm."""
    quarters = 4
    step = length_mm / quarters
    pts = []
    for i, thick in enumerate(thick_at):
        x0 = i * step
        pts.append((x0, 0.0))
        pts.append((x0 + step, 0.0))
    for i in reversed(range(quarters)):
        thick = thick_at[i]
        x0 = i * step
        pts.append((x0 + step, thick))
        pts.append((x0, thick))
    a = math.radians(angle_deg)
    c, s = math.cos(a), math.sin(a)
    return [((x * c - y * s) * px_per_mm, (x * s + y * c) * px_per_mm) for x, y in pts]


def _tool_outline(length_mm=120.0, width_mm=20.0):
    return [(-length_mm / 2, -width_mm / 2), (length_mm / 2, -width_mm / 2),
            (length_mm / 2, width_mm / 2), (-length_mm / 2, width_mm / 2)]


def _pts(pairs):
    return [{"x": float(x), "y": float(y)} for x, y in pairs]


def _bin(depth=20.0):
    """A 4x4 bin (interior +-81 mm): a 120 mm tool is not clipped by the interior rect."""
    return GenerateRequest(cutout_depth=depth, grid_x=4, grid_y=4, stacking_lip=False)


def _profile(axis_deg=0.0, stations=None, t_max=30.0, step_mm=0.1):
    stations = stations or [
        {"f": 0.0, "thickness_mm": 30.0},
        {"f": 0.5, "thickness_mm": 30.0},
        {"f": 1.0, "thickness_mm": 12.0},
    ]
    return {"axis_deg": axis_deg, "t_max": t_max, "step_mm": step_mm, "stations": stations}


# ------------------------------------------------------------------ the profile along an axis

def test_the_axis_of_a_silhouette_is_its_long_side_at_any_angle():
    assert silhouette_axis(_side_silhouette([10, 10, 10, 10])) == pytest.approx(0.0, abs=0.5)
    tilted = silhouette_axis(_side_silhouette([10, 10, 10, 10], angle_deg=35.0))
    assert tilted == pytest.approx(35.0, abs=1.0)
    # a tall portrait silhouette has its axis along +y
    assert abs(silhouette_axis([(0, 0), (10, 0), (10, 200), (0, 200)])) == pytest.approx(90.0, abs=0.5)


def test_the_axis_is_a_parameter_not_an_assumption():
    # the same silhouette measured along its own long axis and along the perpendicular
    pts = _side_silhouette([10, 10, 10, 10])
    along = silhouette_stations(pts, 0.1, stations=8)
    across = silhouette_stations(pts, 0.1, stations=8, axis_deg=90.0)
    assert len(along) == 8
    assert max(t for _, t in along) == pytest.approx(10.0, abs=0.2)
    # measured across its own long axis the stations run along the 10 mm width and the
    # thickness measured perpendicular to that axis is the 120 mm length
    assert len(across) == 8
    assert max(t for _, t in across) == pytest.approx(120.0, abs=1.0)
    # 8 stations across a 10 mm width: centres 1/16 in from each end, so 10 * 7/8 apart
    assert across[-1][0] - across[0][0] == pytest.approx(10.0 * 7 / 8, abs=0.2)


def test_stations_measure_the_thickness_each_band_actually_has():
    # 4 quarters: 30, 30, 14, 12 mm
    pts = _side_silhouette([30, 30, 14, 12])
    stations = silhouette_stations(pts, 0.1, stations=4)
    assert [round(t) for _, t in stations] == [30, 30, 14, 12]
    # the silhouette is 120 mm long: stations run from 0 to 120 and are evenly spaced
    us = [u for u, _ in stations]
    assert us[0] == pytest.approx(15.0, abs=1.0)
    assert us[-1] == pytest.approx(105.0, abs=1.0)


def test_a_tilted_side_photo_measures_the_same_profile():
    flat = silhouette_stations(_side_silhouette([30, 30, 14, 12]), 0.1, stations=4)
    tilted = silhouette_stations(_side_silhouette([30, 30, 14, 12], angle_deg=25.0), 0.1, stations=4)
    assert [round(t) for _, t in flat] == [30, 30, 14, 12]
    assert [round(t) for _, t in tilted] == [30, 30, 14, 12]


def test_stations_refuse_a_bad_scale_or_an_empty_silhouette():
    with pytest.raises(ValueError, match="positive"):
        silhouette_stations(_side_silhouette([10, 10, 10, 10]), 0.0)
    with pytest.raises(ValueError):
        silhouette_stations([(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)], 0.1)


def test_the_profile_is_laid_onto_the_tool_by_fraction_of_its_length():
    # a 120 mm tool: the side profile's 4 stations land on the tool's own extent along the axis
    pts = _side_silhouette([30, 30, 14, 12])
    profile = profile_stations(pts, 0.1, _tool_outline(120.0), stations=4)
    assert [s["thickness_mm"] for s in profile] == [30, 30, 14, 12]
    us = [s["u"] for s in profile]
    assert us[0] == pytest.approx(-60.0, abs=2.0)
    assert us[-1] == pytest.approx(60.0, abs=2.0)
    assert us == sorted(us)


def test_a_flipped_side_photo_reverses_the_profile():
    pts = _side_silhouette([30, 30, 14, 12])
    straight = profile_stations(pts, 0.1, _tool_outline(120.0), stations=4)
    flipped = profile_stations(pts, 0.1, _tool_outline(120.0), stations=4, flip=True)
    assert [s["thickness_mm"] for s in flipped] == [12, 14, 30, 30]
    # the u positions stay put: only the thickness order reversed
    assert [s["u"] for s in flipped] == [s["u"] for s in straight]


def test_the_profile_never_claims_a_tool_thicker_than_its_measured_thickness():
    pts = _side_silhouette([33, 33, 14, 12])
    profile = profile_stations(pts, 0.1, _tool_outline(120.0), stations=4, t_max=30.0)
    assert max(s["thickness_mm"] for s in profile) == 30.0


def test_a_profile_can_be_measured_along_any_axis():
    pts = _side_silhouette([30, 30, 14, 12])
    outline = _tool_outline(120.0, 40.0)
    along_long = profile_stations(pts, 0.1, outline, stations=4, axis_deg=tool_axis(outline))
    along_short = profile_stations(pts, 0.1, outline, stations=4, axis_deg=tool_axis(outline) + 90.0)
    # both are valid profiles; the short axis spans the outline's 40 mm width, not its 120 mm length
    assert along_short[-1]["u"] - along_short[0]["u"] == pytest.approx(40.0, abs=2.0)
    assert along_long[-1]["u"] - along_long[0]["u"] == pytest.approx(120.0, abs=2.0)


# ------------------------------------------------------------------ depth(u) and its bands

def test_the_depth_rule_is_half_the_max_plus_the_station():
    stations = [{"u": 0.0, "thickness_mm": 33.0}, {"u": 30.0, "thickness_mm": 13.0}]
    bands = depth_bands(stations, t_max=33.0)
    depths = [d for _, _, d in bands]
    # the handle's floor is at its full 33 mm (its top sits flush with the top face); the
    # 13 mm bit holder's floor is at (33 + 13)/2 = 23 mm, 10 mm above the handle floor
    assert depths == [pytest.approx(33.0), pytest.approx(23.0)]
    # no band is deeper than the tool's own thickness
    assert max(depths) <= 33.0


def test_bands_never_exceed_the_thickness_and_merge_equal_levels():
    stations = [
        {"u": 0.0, "thickness_mm": 30.0},
        {"u": 20.0, "thickness_mm": 30.0},
        {"u": 40.0, "thickness_mm": 12.0},
        {"u": 60.0, "thickness_mm": 12.0},
    ]
    bands = depth_bands(stations, t_max=30.0)
    assert len(bands) == 2  # two levels, not four
    assert bands[0][2] == pytest.approx(30.0)
    assert bands[1][2] == pytest.approx(21.0)
    # adjacent bands share an edge: no gap the pocket could leak through
    assert bands[0][1] == pytest.approx(bands[1][0])


def test_the_depth_step_is_the_knob_for_foam_and_printing():
    stations = [{"u": 0.0, "thickness_mm": 33.0}, {"u": 30.0, "thickness_mm": 13.0}]
    fine = [d for _, _, d in depth_bands(stations, 33.0, step=0.1)]
    coarse = [d for _, _, d in depth_bands(stations, 33.0, step=2.0)]
    assert fine == [pytest.approx(33.0), pytest.approx(23.0)]
    # a 2 mm knife pass rounds every level up to a cuttable depth: 23 -> 24, 33 -> 34
    assert coarse == [pytest.approx(34.0), pytest.approx(24.0)]
    assert quantise_depth_up(23.0, 2.0) == 24.0
    assert quantise_depth_up(23.0, 0.1) == pytest.approx(23.0)


def test_a_single_level_profile_is_one_band():
    stations = [{"u": 0.0, "thickness_mm": 20.0}, {"u": 40.0, "thickness_mm": 20.0}]
    bands = depth_bands(stations, t_max=20.0)
    assert len(bands) == 1
    assert bands[0][2] == pytest.approx(20.0)


def test_merging_keeps_the_outer_ends_of_the_chain():
    bands = [(0.0, 10.0, 15.0), (10.0, 20.0, 15.0), (20.0, 30.0, 21.0)]
    merged = merge_bands(bands)
    assert merged == [(0.0, 20.0, 15.0), (20.0, 30.0, 21.0)]


def test_no_stations_means_no_bands():
    assert depth_bands([], 30.0) == []


# ------------------------------------------------------------------ the generated pocket

def _cut_with_profile(profile, outline=None, depth_override=33.0, wall_top=40.0, max_depth=33.0,
                      depth=20.0):
    outline = outline or _tool_outline(120.0, 20.0)
    poly = ScaledPolygon("p1", outline, "screwdriver", depth_override=depth_override,
                         depth_profile=profile)
    cfg = _bin(depth)
    return _make_polygon_cutouts([poly], cfg, wall_top_z=wall_top, max_depth=max_depth,
                                 offset_x=0.0, offset_y=0.0)


def test_a_profile_cuts_a_pocket_whose_floor_rises_under_the_thin_end():
    # 120 mm long: the handle half is 30 mm thick, the bit-holder half 12 mm
    profile = _profile(axis_deg=0.0, stations=[
        {"f": 0.0, "thickness_mm": 30.0},
        {"f": 0.45, "thickness_mm": 30.0},
        {"f": 0.55, "thickness_mm": 12.0},
        {"f": 1.0, "thickness_mm": 12.0},
    ], t_max=30.0)
    cutter = _cut_with_profile(profile)
    assert cutter is not None
    bb = cutter.bounding_box()
    # the cut spans the top face down to the handle's own 30 mm; the thin end is 21 mm
    assert bb[2] == pytest.approx(40.0 - 30.0, abs=0.05)
    assert bb[5] == pytest.approx(40.0 + 0.01, abs=0.05)
    # the handle side (x < 0) is 30 mm deep; the thin side (x > 0) is 21 mm deep
    handle_slab = cutter.slice(40.0 - 25.0)  # inside the handle band only
    thin_slab = cutter.slice(40.0 - 20.0)    # inside both bands
    assert handle_slab.area() > 0
    assert thin_slab.area() > 0
    handle_bounds = handle_slab.bounds()
    thin_bounds = thin_slab.bounds()
    # the deep band only reaches the handle half; the thin band spans the whole outline
    assert handle_bounds[2] < 10.0
    assert thin_bounds[2] == pytest.approx(60.0, abs=1.0)
    assert handle_bounds[2] < thin_bounds[2]


def test_a_profile_along_another_axis_still_bands_the_pocket():
    # the profile runs across the tool (axis 90 deg), not along its length
    profile = _profile(axis_deg=90.0, stations=[
        {"f": 0.0, "thickness_mm": 20.0},
        {"f": 1.0, "thickness_mm": 8.0},
    ], t_max=20.0)
    cutter = _cut_with_profile(profile, outline=_tool_outline(40.0, 20.0), depth_override=20.0,
                               max_depth=20.0)
    assert cutter is not None
    bb = cutter.bounding_box()
    # depth rule: 20 at the thick side, (20+8)/2 = 14 at the thin side
    assert bb[2] == pytest.approx(40.0 - 20.0, abs=0.05)
    upper = cutter.slice(40.0 - 19.0)   # just above the shallow band's floor
    lower = cutter.slice(40.0 - 15.0)   # just above the deep band's floor
    assert upper.area() > 0
    assert lower.area() > upper.area()  # the deep band is wider than the shallow one
    # the shallow band sits at one end of the short axis (y), the deep one at the other
    assert upper.bounds()[3] < 5.0 or upper.bounds()[1] > -5.0


def test_the_thickest_station_sits_flush_with_the_top_face():
    profile = _profile(axis_deg=0.0, stations=[
        {"f": 0.0, "thickness_mm": 12.0},
        {"f": 0.5, "thickness_mm": 30.0},
        {"f": 1.0, "thickness_mm": 12.0},
    ], t_max=30.0)
    cutter = _cut_with_profile(profile)
    bb = cutter.bounding_box()
    # the middle band is (30 + 30)/2 = 30 mm under the top
    assert bb[2] == pytest.approx(40.0 - 30.0, abs=0.05)
    # the two thin ends are at (30 + 12)/2 = 21 mm, so 20 mm down the whole 120 mm is cut
    full = cutter.slice(40.0 - 20.0)
    assert full.area() == pytest.approx(120.0 * 20.0, abs=1.0)
    # 22 mm down only the middle band is left: 60 mm long, 20 mm wide
    shallow = cutter.slice(40.0 - 22.0)
    assert shallow.area() == pytest.approx(60.0 * 20.0, abs=1.0)
    # and the middle band reaches the full 30 mm under the top face
    deep = cutter.slice(40.0 - 29.0)
    assert deep.area() == pytest.approx(60.0 * 20.0, abs=1.0)
    assert deep.bounds()[0] == pytest.approx(-30.0, abs=0.5)
    assert deep.bounds()[2] == pytest.approx(30.0, abs=0.5)


def test_a_tool_with_no_profile_is_cut_flat_as_before():
    cutter = _cut_with_profile(None, depth_override=9.5, max_depth=21.0, wall_top=28.0)
    assert cutter is not None
    assert cutter.bounding_box()[2] == pytest.approx(28.0 - 9.5, abs=0.05)


def test_a_flat_profile_is_cut_flat_as_before():
    profile = _profile(axis_deg=0.0, stations=[
        {"f": 0.0, "thickness_mm": 20.0},
        {"f": 1.0, "thickness_mm": 20.0},
    ], t_max=20.0)
    cutter = _cut_with_profile(profile, depth_override=20.0, max_depth=20.0, wall_top=40.0)
    assert cutter is not None
    assert cutter.bounding_box()[2] == pytest.approx(40.0 - 20.0, abs=0.05)


def test_an_override_caps_every_band():
    profile = _profile(axis_deg=0.0, stations=[
        {"f": 0.0, "thickness_mm": 30.0},
        {"f": 1.0, "thickness_mm": 12.0},
    ], t_max=30.0)
    # unbounded, the thick half cuts to its full 30 mm
    unbounded = _cut_with_profile(profile, depth_override=33.0, max_depth=33.0, wall_top=40.0)
    assert unbounded.bounding_box()[2] == pytest.approx(40.0 - 30.0, abs=0.05)
    # an override shallower than the deepest band caps the whole pocket at the override
    cutter = _cut_with_profile(profile, depth_override=16.0, max_depth=33.0, wall_top=40.0)
    assert cutter is not None
    assert cutter.bounding_box()[2] == pytest.approx(40.0 - 16.0, abs=0.05)
    # and the floor is flat at the override: the full outline is cut there, and nothing below
    assert cutter.slice(40.0 - 15.5).area() == pytest.approx(120.0 * 20.0, abs=1.0)
    assert cutter.slice(40.0 - 16.5).area() == 0


def test_the_band_edges_are_a_fraction_of_the_outline_not_its_vertices():
    # the same profile on a smoothed/cleared outline of a different vertex count lands the
    # ridge at the same place on the tool
    profile = _profile(axis_deg=0.0, stations=[
        {"f": 0.0, "thickness_mm": 30.0},
        {"f": 0.5, "thickness_mm": 12.0},
        {"f": 1.0, "thickness_mm": 12.0},
    ], t_max=30.0)
    coarse = _cut_with_profile(profile)
    dense_outline = [
        (-60.0 + 120.0 * i / 40.0, 10.0 * math.sin(math.pi * i / 40.0))
        for i in range(41)
    ]
    dense = _cut_with_profile(profile, outline=dense_outline)
    # the ridge between the two levels sits at the same u on both
    def ridge_x(cutter):
        return cutter.slice(40.0 - 22.0).bounds()[2]

    # the level edge sits at the midpoint between the two stations (u = -30 mm on the
    # 120 mm tool), on both outlines -- it follows the profile, not the vertex list
    assert ridge_x(coarse) == pytest.approx(-30.0, abs=2.0)
    assert ridge_x(dense) == pytest.approx(-30.0, abs=2.0)


# ------------------------------------------------------------------ the record and the sync

def test_a_tool_keeps_its_profile_with_its_axis_and_step():
    tool = Tool(
        id="t1", name="wera", points=_pts(_tool_outline(120.0)),
        thickness_mm=30.0,
        thickness_profile=ThicknessProfile(
            axis_deg=12.5, step_mm=0.5,
            stations=[ThicknessStation(u=-60.0, thickness_mm=30.0),
                      ThicknessStation(u=60.0, thickness_mm=12.0)],
        ),
    )
    dumped = tool.model_dump()
    assert dumped["thickness_profile"]["axis_deg"] == 12.5
    assert dumped["thickness_profile"]["step_mm"] == 0.5
    assert dumped["thickness_profile"]["stations"][1]["thickness_mm"] == 12.0
    back = Tool(**dumped)
    assert back.thickness_profile.stations[0].u == -60.0


def test_the_profile_request_defaults_to_the_long_axis_and_a_fine_step():
    req = ThicknessProfileRequest(session_id="side-1")
    assert req.axis_deg is None
    assert req.flip is False
    assert req.stations == 16
    assert req.step_mm == 0.1


def test_sync_carries_the_profile_to_the_placement():
    tool = Tool(
        id="t1", name="wera", points=_pts(_tool_outline(120.0)), thickness_mm=30.0,
        thickness_profile=ThicknessProfile(
            axis_deg=0.0, stations=[ThicknessStation(u=-60.0, thickness_mm=30.0)],
        ),
    )
    placed = PlacedTool(id="p1", tool_id="t1", name="wera", points=list(tool.points))
    bin_data = BinModel(id="b1", placed_tools=[placed])
    assert sync_placed_tools(bin_data, {"t1": tool}) is True
    assert bin_data.placed_tools[0].thickness_profile is not None
    assert bin_data.placed_tools[0].thickness_profile.axis_deg == 0.0
    assert sync_placed_tools(bin_data, {"t1": tool}) is False


def test_the_generator_profile_turns_with_the_placement_rotation():
    outline = _tool_outline(120.0, 20.0)
    stored = ThicknessProfile(
        axis_deg=0.0, t_max=30.0,
        stations=[ThicknessStation(u=-60.0, thickness_mm=30.0),
                  ThicknessStation(u=60.0, thickness_mm=12.0)],
    )
    unrotated = generation_profile(stored, outline, rotation_deg=0.0)
    rotated = generation_profile(stored, outline, rotation_deg=90.0)
    assert unrotated["axis_deg"] == 0.0
    assert rotated["axis_deg"] == 90.0
    # the stations are fractions of the outline's extent along its own axis: 0 and 1
    assert unrotated["stations"][0]["f"] == pytest.approx(0.0, abs=0.02)
    assert unrotated["stations"][-1]["f"] == pytest.approx(1.0, abs=0.02)
    assert unrotated["t_max"] == 30.0


def test_extent_along_follows_the_axis_direction():
    pts = _tool_outline(120.0, 20.0)
    assert extent_along(pts, 0.0) == pytest.approx((-60.0, 60.0))
    lo, hi = extent_along(pts, 90.0)
    assert (lo, hi) == pytest.approx((-10.0, 10.0))
