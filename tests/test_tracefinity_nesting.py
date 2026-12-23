"""Space-efficient bin layout and nest padding in the packaged Tracefinity.

Proves the backend half of the bin-layout patch: BinParams accepts nest_padding within
bounds, the packer rotates only in quarter turns, keeps the padding between pockets and
to the bin wall, sizes the grid with the same formula as auto-size, and is deterministic.
"""

from __future__ import annotations

import math

import pytest
from pydantic import ValidationError
from shapely.geometry import Polygon

from app.models.schemas import BinConfig, BinParams, BinUpdateRequest, FingerHole
from app.services.nesting import (
    NestInput,
    clamp_channels_to_wall,
    grid_for,
    layout_violations,
    nest_placed_tools,
    optimise_placed_tools,
    reset_orientation,
)


def _rect(w: float, h: float) -> list[tuple[float, float]]:
    return [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]


def _tool(tid: str, w: float, h: float, rotation: float = 0.0, holes=None) -> NestInput:
    return NestInput(tid, _rect(w, h), holes or [], [], rotation)


def _nest(tools, padding, clearance=1.0, inset=2.6, half=False):
    results, gx, gy = nest_placed_tools(tools, clearance, padding, inset, half)
    assert layout_violations(results, gx, gy, clearance, padding, inset) == []
    return results, gx, gy


def test_schema_accepts_nest_padding_and_bounds_it():
    assert BinParams().nest_padding == 0.0
    assert BinParams(nest_padding=2.5).nest_padding == 2.5
    cfg = BinConfig(nest_padding=4.0)
    req = BinUpdateRequest(bin_config=cfg)
    assert req.bin_config.nest_padding == 4.0
    for bad in (-0.1, 20.5):
        with pytest.raises(ValidationError):
            BinParams(nest_padding=bad)


def test_grid_formula_matches_autosize_and_adds_padding_on_both_sides():
    # a 70 x 50 mm outline with 1 mm clearance spans a 72 x 52 mm pocket; lip inset 2.6 mm:
    #   width  72 + 2*2.6 + 0.5 = 77.7 -> 2 units; 4 mm padding -> 85.7 -> 3 units
    #   height 52 + 2*2.6 + 0.5 = 57.7 -> 2 units either way
    assert grid_for(72.0, 52.0, 0.0, 2.6) == (2.0, 2.0)
    assert grid_for(72.0, 52.0, 4.0, 2.6) == (3.0, 2.0)
    # half-grid bases snap to 21 mm steps
    assert grid_for(72.0, 52.0, 0.0, 2.6, half_grid_base=True) == (2.0, 1.5)


def test_single_tool_takes_the_cheapest_orientation():
    results, gx, gy = _nest([_tool("a", 160.0, 50.0)], padding=0.0)
    assert (gx, gy) == (4.0, 2.0)
    assert results[0].rotation == 0.0
    # centred in the grid: the pocket box centre is the bin centre
    pocket = Polygon(results[0].points).buffer(1.0, join_style=2)
    b = pocket.bounds
    assert (b[0] + b[2]) / 2 == pytest.approx(gx * 42.0 / 2.0, abs=1e-6)
    assert (b[1] + b[3]) / 2 == pytest.approx(gy * 42.0 / 2.0, abs=1e-6)
    xs = [p[0] for p in results[0].points]
    ys = [p[1] for p in results[0].points]
    assert (max(xs) - min(xs)) == pytest.approx(160.0, abs=1e-6)
    assert (max(ys) - min(ys)) == pytest.approx(50.0, abs=1e-6)


def test_pre_rotated_tools_are_normalised_before_packing():
    # a tool rotated 37 degrees on the canvas comes back at a quarter turn
    rad = math.radians(37.0)
    cos_a, sin_a = math.cos(rad), math.sin(rad)
    cx = 50.0
    cy = 20.0
    pts = [
        (cx + (x - 50.0) * cos_a - (y - 20.0) * sin_a, cy + (x - 50.0) * sin_a + (y - 20.0) * cos_a)
        for x, y in _rect(100.0, 40.0)
    ]
    tool = NestInput("a", pts, [], [], 37.0)
    reset = reset_orientation(tool)
    assert reset.rotation == 0.0
    results, gx, gy = _nest([tool], padding=0.0)
    assert results[0].rotation % 90.0 == 0.0
    xs = [p[0] for p in results[0].points]
    ys = [p[1] for p in results[0].points]
    assert (max(xs) - min(xs)) == pytest.approx(100.0, abs=1e-6)
    assert (max(ys) - min(ys)) == pytest.approx(40.0, abs=1e-6)
    assert (gx, gy) == (3.0, 2.0)


def test_two_tools_share_a_bin_cheaper_than_separate():
    a = _tool("a", 100.0, 100.0)
    b = _tool("b", 100.0, 100.0)
    results, gx, gy = _nest([a, b], padding=0.0)
    assert len(results) == 2
    assert int(gx * gy) == 15
    # two separate bins would need 3x3 cells each (18)
    single_gx, single_gy = grid_for(102.0, 102.0, 0.0, 2.6)
    assert int(gx * gy) < 2 * int(single_gx * single_gy)
    assert all(r.rotation % 90.0 == 0.0 for r in results)


def test_pockets_keep_the_padding_between_them_and_to_the_wall():
    for padding in (0.0, 1.0, 2.0, 3.0):
        results, gx, gy = _nest([_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)], padding=padding)
        pockets = [Polygon(r.points).buffer(1.0, join_style=2) for r in results]
        gap = pockets[0].distance(pockets[1])
        assert gap >= padding - 1e-6, (padding, gap)
        for pocket in pockets:
            b = pocket.bounds
            # the pocket edge keeps the padding from the bin edge (inset + padding)
            assert b[0] >= 2.6 + padding - 1e-6
            assert b[1] >= 2.6 + padding - 1e-6
            assert b[2] <= gx * 42.0 - 2.6 - padding + 1e-6
            assert b[3] <= gy * 42.0 - 2.6 - padding + 1e-6


def test_padding_is_the_rib_between_pockets_not_twice_it():
    """The halo around each outline may overlap another tool: the gap between two tools is
    the padding, and the material from a pocket to the bin wall is the same padding."""
    for padding in (1.0, 5.0):
        results, gx, gy = _nest([_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)], padding=padding)
        outlines = [Polygon(r.points) for r in results]
        pockets = [o.buffer(1.0, join_style=2) for o in outlines]
        # pocket-to-pocket gap is the padding (never less, and the packer is tight to 0.5 mm)
        pgap = pockets[0].distance(pockets[1])
        assert padding - 1e-6 <= pgap <= padding + 0.5, (padding, pgap)
        assert outlines[0].distance(outlines[1]) == pytest.approx(pgap + 2.0 * 1.0, abs=0.05)
        # outline-to-bin-edge margin = inset + clearance + padding
        for o in outlines:
            b = o.bounds
            assert b[0] >= 2.6 + 1.0 + padding - 1e-6
            assert b[1] >= 2.6 + 1.0 + padding - 1e-6
            assert b[2] <= gx * 42.0 - (2.6 + 1.0 + padding) + 1e-6
            assert b[3] <= gy * 42.0 - (2.6 + 1.0 + padding) + 1e-6


def test_more_padding_never_shrinks_the_bin():
    tools = [_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)]
    cells = []
    for padding in (0.0, 2.0, 4.0):
        _results, gx, gy = _nest(tools, padding=padding)
        cells.append(int(gx * gy))
    assert cells[0] <= cells[1] <= cells[2]
    assert cells[2] > cells[0]


def test_layout_violations_flags_a_gap_below_the_padding():
    results, gx, gy = _nest([_tool("a", 100.0, 100.0), _tool("b", 100.0, 100.0)], padding=2.0)
    assert layout_violations(results, gx, gy, 1.0, 2.0, 2.6) == []
    import dataclasses
    pa = Polygon(results[0].points).buffer(1.0, join_style=2)
    pb = Polygon(results[1].points).buffer(1.0, join_style=2)
    gap = pa.distance(pb)
    # slide b toward a along the line of centres until the pocket gap is 1 mm
    ca, cb = pa.centroid, pb.centroid
    dist = math.hypot(cb.x - ca.x, cb.y - ca.y)
    step = (dist - gap + 1.0) / dist
    dx, dy = (ca.x - cb.x) * step, (ca.y - cb.y) * step
    moved = [results[0], dataclasses.replace(results[1], points=[(x + dx, y + dy) for x, y in results[1].points])]
    problems = layout_violations(moved, gx, gy, 1.0, 2.0, 2.6)
    assert any("between pockets" in p for p in problems), problems


def test_nest_is_deterministic():
    first = _nest([_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)], padding=2.0)
    second = _nest([_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)], padding=2.0)
    assert first[1:] == second[1:]
    for r1, r2 in zip(first[0], second[0]):
        assert r1.rotation == r2.rotation
        assert r1.points == pytest.approx(r2.points, abs=1e-9)


def test_finger_holes_and_rings_travel_with_the_tool():
    holes = [{"id": "fh1", "x": 25.0, "y": 20.0, "rotation": 0.0, "radius": 8.0}]
    tool = NestInput("a", _rect(50.0, 40.0), holes, [[(10.0, 10.0), (20.0, 10.0), (20.0, 20.0)]], 0.0)
    results, _gx, _gy = _nest([tool], padding=1.0)
    r = results[0]
    xs = [p[0] for p in r.points]
    ys = [p[1] for p in r.points]
    hole = r.finger_holes[0]
    assert min(xs) <= hole["x"] <= max(xs)
    assert min(ys) <= hole["y"] <= max(ys)
    # the hole sits at the same offset from the outline corner as in the input
    assert hole["x"] - min(xs) == pytest.approx(25.0, abs=1e-6)
    assert hole["y"] - min(ys) == pytest.approx(20.0, abs=1e-6)
    ring = r.interior_rings[0]
    assert ring[0][0] - min(xs) == pytest.approx(10.0, abs=1e-6)
    assert ring[0][1] - min(ys) == pytest.approx(10.0, abs=1e-6)


def test_clearance_is_kept_to_the_wall_without_padding():
    # the pocket (outline + clearance) keeps the inset from the wall even at padding 0
    results, gx, gy = _nest([_tool("a", 200.0, 100.0)], padding=0.0, clearance=1.0)
    pocket = Polygon(results[0].points).buffer(1.0, join_style=2)
    b = pocket.bounds
    assert b[0] >= 2.6 - 1e-6
    assert b[2] <= gx * 42.0 - 2.6 + 1e-6


def test_empty_input_is_rejected():
    with pytest.raises(ValueError):
        nest_placed_tools([], 1.0, 0.0, 2.6)


# --- the container optimiser: smallest container, wide or tall -------------------------


def _optimise(tools, padding, orientation="wide", clearance=1.0, inset=2.6, half=False):
    results, gx, gy = optimise_placed_tools(tools, clearance, padding, inset, half, orientation)
    assert layout_violations(results, gx, gy, clearance, padding, inset) == []
    return results, gx, gy


def test_optimise_finds_a_smaller_container_than_nest():
    """Three tools the greedy packer leaves in 4x4 (16 cells) fit a 5x3 (15 cells) bin."""
    tools = [_tool("a", 100.0, 100.0), _tool("b", 100.0, 50.0), _tool("c", 50.0, 50.0)]
    _nr, ngx, ngy = nest_placed_tools(tools, 1.0, 0.0, 2.6, False)
    assert int(ngx * ngy) == 16
    results, gx, gy = _optimise(tools, padding=0.0, orientation="wide")
    assert (gx, gy) == (5.0, 3.0)
    assert int(gx * gy) < int(ngx * ngy)
    assert all(r.rotation % 90.0 == 0.0 for r in results)


def test_optimise_keeps_the_requested_container_shape():
    tools = [_tool("a", 100.0, 100.0), _tool("b", 100.0, 50.0), _tool("c", 50.0, 50.0)]
    wide, wgx, wgy = _optimise(tools, padding=0.0, orientation="wide")
    tall, tgx, tgy = _optimise(tools, padding=0.0, orientation="tall")
    assert wgx >= wgy, (wgx, wgy)
    assert tgy >= tgx, (tgx, tgy)
    # the shape is a choice, not a cost: wide and tall hold the tools in the same cells
    assert int(wgx * wgy) == int(tgx * tgy)


def test_optimise_keeps_the_padding_as_a_rib_and_from_the_wall():
    tools = [_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)]
    for padding in (0.0, 1.0, 2.0, 5.0):
        results, gx, gy = _optimise(tools, padding=padding)
        pockets = [Polygon(r.points).buffer(1.0, join_style=2) for r in results]
        assert pockets[0].distance(pockets[1]) >= padding - 1e-6, (padding, pockets[0].distance(pockets[1]))
        for pk in pockets:
            b = pk.bounds
            assert b[0] >= 2.6 + padding - 1e-6
            assert b[1] >= 2.6 + padding - 1e-6
            assert b[2] <= gx * 42.0 - 2.6 - padding + 1e-6
            assert b[3] <= gy * 42.0 - 2.6 - padding + 1e-6


def test_optimise_is_deterministic_and_never_worse_than_nest():
    tools = [_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)]
    first = _optimise(tools, padding=2.0)
    second = _optimise(tools, padding=2.0)
    assert first[1:] == second[1:]
    for r1, r2 in zip(first[0], second[0]):
        assert r1.rotation == r2.rotation
        assert r1.points == pytest.approx(r2.points, abs=1e-9)
    _nr, ngx, ngy = nest_placed_tools(tools, 1.0, 2.0, 2.6, False)
    assert int(first[1] * first[2]) <= int(ngx * ngy)


def test_optimise_snaps_to_half_grid_steps_when_the_base_is_half_grid():
    tools = [_tool("a", 60.0, 60.0)]
    _r, gx, gy = _optimise(tools, padding=0.0, half=True)
    assert abs(gx * 2 - round(gx * 2)) < 1e-9 and abs(gy * 2 - round(gy * 2)) < 1e-9


def test_optimise_falls_back_to_the_nest_layout_in_the_requested_shape():
    """With no search budget the optimiser still answers in the requested orientation."""
    tools = [_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)]
    results, gx, gy = optimise_placed_tools(tools, 1.0, 2.0, 2.6, False, "tall", node_budget=0)
    assert gy >= gx, (gx, gy)
    assert int(gx * gy) == 15
    assert layout_violations(results, gx, gy, 1.0, 2.0, 2.6) == []
    assert all(r.rotation % 90.0 == 0.0 for r in results)


def test_optimise_rejects_an_unknown_orientation():
    with pytest.raises(ValueError):
        optimise_placed_tools([_tool("a", 60.0, 60.0)], 1.0, 0.0, 2.6, False, "square")


def test_nest_request_carries_the_container_orientation():
    from app.models.schemas import NestBinRequest

    assert NestBinRequest().orientation is None
    assert NestBinRequest(padding=2.0, orientation="tall").orientation == "tall"
    with pytest.raises(ValidationError):
        NestBinRequest(orientation="square")


def _channel(x: float, y: float, rotation: float = 0.0) -> FingerHole:
    return FingerHole(id="c1", x=x, y=y, radius=13.0, width=60.0, height=26.0,
                      rotation=rotation, shape="stadium")


def test_a_channel_near_the_wall_is_pulled_inside_the_shrunken_grid():
    """The grid shrank under a bin-level slot: nest/optimise clamp it to the wall keep-out."""
    # a 5 x 4 grid is 210 x 168 mm; padding 10, clearance 1, inset 2.6 -> keep-out 13.6 mm
    ch = _channel(180.0, 42.0)  # spans x 150..210: flush against the wall
    clamp_channels_to_wall([ch], 5.0, 4.0, 1.0, 10.0, 2.6)
    assert ch.x == pytest.approx(210.0 - 13.6 - 30.0)
    assert ch.y == pytest.approx(42.0)


def test_a_channel_already_inside_the_keepout_is_left_alone():
    ch = _channel(100.0, 80.0)
    clamp_channels_to_wall([ch], 5.0, 4.0, 1.0, 10.0, 2.6)
    assert (ch.x, ch.y) == (100.0, 80.0)


def test_a_channel_wider_than_the_keepout_is_centred():
    # a 2 x 2 grid is 84 mm: the 60 mm footprint cannot keep 13.6 mm on both sides (14.8 mm
    # of interior left), so the channel is centred on that axis and clamped on the other
    ch = _channel(10.0, 10.0)
    clamp_channels_to_wall([ch], 2.0, 2.0, 1.0, 10.0, 2.6)
    assert ch.x == pytest.approx(42.0)
    assert ch.y == pytest.approx(13.6 + 13.0)


def test_a_rotated_channel_is_clamped_by_its_rotated_footprint():
    # a 60 x 26 stadium turned 90 degrees is 26 wide and 60 tall: half extents 13 x 30
    ch = _channel(58.0, 150.0, rotation=90.0)
    clamp_channels_to_wall([ch], 5.0, 4.0, 1.0, 10.0, 2.6)
    assert ch.x == pytest.approx(58.0)
    assert ch.y == pytest.approx(168.0 - 13.6 - 30.0)


def test_nest_pulls_a_finger_channel_inside_the_packed_grid():
    tools = [_tool("a", 70.0, 50.0), _tool("b", 70.0, 50.0)]
    results, gx, gy = nest_placed_tools(tools, 1.0, 10.0, 2.6, False)
    assert layout_violations(results, gx, gy, 1.0, 10.0, 2.6) == []
    ch = _channel(gx * 42.0 + 20.0, 42.0)  # left over from a wider bin
    clamp_channels_to_wall([ch], gx, gy, 1.0, 10.0, 2.6)
    margin = 2.6 + 1.0 + 10.0
    assert ch.x + 30.0 <= gx * 42.0 - margin + 1e-6
    assert ch.x - 30.0 >= margin - 1e-6


# --- finger holes are part of the tool's keep-out shape ----------------------------------


def _dish(x: float, y: float, r: float = 15.0, **over) -> dict:
    hole = {"id": "h1", "x": x, "y": y, "radius": r, "rotation": 0.0, "shape": "circle"}
    hole.update(over)
    return hole


def _dish_polygon(hole: dict) -> Polygon:
    """The 24-gon the editor's cutoutFootprint draws for a circle."""
    seg = 24
    return Polygon([
        (hole["x"] + hole["radius"] * math.cos(2.0 * math.pi * i / seg),
         hole["y"] + hole["radius"] * math.sin(2.0 * math.pi * i / seg))
        for i in range(seg)
    ])


def _packed(name: str, tools, padding: float, clearance: float = 1.0, inset: float = 2.6):
    if name == "nest":
        return nest_placed_tools(tools, clearance, padding, inset, False)
    return optimise_placed_tools(tools, clearance, padding, inset, False, "wide")


def test_a_finger_hole_past_the_outline_keeps_the_wall_keep_out():
    """A sphere dish sits at the handle edge, past the outline (the 2101G's two dishes do).
    A packer that keeps only the outline inside the wall margin leaves the dish through the
    wall; the editor clamps a cutout footprint to the same margin (inset + clearance + padding)."""
    tool = NestInput("a", _rect(100.0, 50.0), [_dish(50.0, 50.0)], [], 0.0)
    clearance, padding, inset = 1.0, 0.0, 2.6
    margin = inset + clearance + padding
    for name in ("nest", "optimise"):
        results, gx, gy = _packed(name, [tool], padding, clearance, inset)
        assert layout_violations(results, gx, gy, clearance, padding, inset) == [], name
        h = results[0].finger_holes[0]
        assert h["y"] + h["radius"] <= gy * 42.0 - margin + 1e-6, (name, h, gy)
        assert h["y"] - h["radius"] >= margin - 1e-6, (name, h)
        assert h["x"] + h["radius"] <= gx * 42.0 - margin + 1e-6, (name, h)


def test_a_finger_hole_past_the_outline_sizes_the_grid():
    """A dish 20 mm above the top edge of a 100 x 50 tool: the pocket fits two grid units
    (84 mm) but the dish's footprint needs three, so the grid is three units tall."""
    tool = NestInput("a", _rect(100.0, 50.0), [_dish(50.0, 70.0)], [], 0.0)
    _nr, _ngx, ngy = nest_placed_tools([tool], 1.0, 0.0, 2.6, False)
    _or, _ogx, ogy = optimise_placed_tools([tool], 1.0, 0.0, 2.6, False, "wide")
    assert ngy == 3.0, ngy
    assert ogy == 3.0, ogy


def test_a_finger_hole_past_the_outline_keeps_the_padding_to_another_tool():
    """A dish on the right edge of a 120 x 30 tool, beside an identical tool: the dish keeps
    the outline gap (2 * clearance + padding) to the other tool's outline."""
    # two wide, short tools the packer lays side by side (6 cells) rather than stacks (8 cells)
    a = NestInput("a", _rect(120.0, 30.0), [_dish(120.0, 15.0, 10.0)], [], 0.0)
    b = NestInput("b", _rect(120.0, 30.0), [_dish(120.0, 15.0, 10.0)], [], 0.0)
    clearance, padding, inset = 1.0, 2.0, 2.6
    need = 2.0 * clearance + padding
    for name in ("nest", "optimise"):
        results, gx, gy = _packed(name, [a, b], padding, clearance, inset)
        by_id = {r.id: r for r in results}
        dish_a = _dish_polygon(by_id["a"].finger_holes[0])
        dish_b = _dish_polygon(by_id["b"].finger_holes[0])
        assert dish_a.distance(Polygon(by_id["b"].points)) >= need - 1e-6, name
        assert dish_b.distance(Polygon(by_id["a"].points)) >= need - 1e-6, name
        assert dish_a.distance(dish_b) >= need - 1e-6, name
        assert layout_violations(results, gx, gy, clearance, padding, inset) == [], name
