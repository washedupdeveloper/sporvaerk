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

from app.models.schemas import BinConfig, BinParams, BinUpdateRequest
from app.services.nesting import (
    NestInput,
    grid_for,
    layout_violations,
    nest_placed_tools,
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
    # 70 x 50 mm outline, 1 mm clearance, lip inset 2.6 mm:
    #   width  70 + 2*1 + 2*2.6 + 0.5 = 77.7 -> 2 units; 4 mm padding -> 85.7 -> 3 units
    #   height 50 + 2*1 + 2*2.6 + 0.5 = 57.7 -> 2 units either way
    assert grid_for(70.0, 50.0, 1.0, 0.0, 2.6) == (2.0, 2.0)
    assert grid_for(70.0, 50.0, 1.0, 4.0, 2.6) == (3.0, 2.0)
    # half-grid bases snap to 21 mm steps
    assert grid_for(70.0, 50.0, 1.0, 0.0, 2.6, half_grid_base=True) == (2.0, 1.5)


def test_single_tool_takes_the_cheapest_orientation():
    results, gx, gy = _nest([_tool("a", 160.0, 50.0)], padding=0.0)
    assert (gx, gy) == (4.0, 2.0)
    assert results[0].rotation == 0.0
    # centred in the grid: the outline box centre is the bin centre
    xs = [p[0] for p in results[0].points]
    ys = [p[1] for p in results[0].points]
    assert (min(xs) + max(xs)) / 2 == pytest.approx(gx * 42.0 / 2.0, abs=1e-6)
    assert (min(ys) + max(ys)) / 2 == pytest.approx(gy * 42.0 / 2.0, abs=1e-6)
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
    single_gx, single_gy = grid_for(100.0, 100.0, 1.0, 0.0, 2.6)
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
            assert b[0] >= 2.6 + padding - 1e-6
            assert b[1] >= 2.6 + padding - 1e-6
            assert b[2] <= gx * 42.0 - 2.6 - padding + 1e-6
            assert b[3] <= gy * 42.0 - 2.6 - padding + 1e-6


def test_more_padding_never_shrinks_the_bin():
    tools = [_tool("a", 160.0, 40.0), _tool("b", 120.0, 50.0)]
    cells = []
    for padding in (0.0, 2.0, 4.0):
        _results, gx, gy = _nest(tools, padding=padding)
        cells.append(int(gx * gy))
    assert cells[0] <= cells[1] <= cells[2]
    assert cells[2] > cells[0]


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
    # clearance must be added for the wall even when padding is 0
    results, gx, gy = _nest([_tool("a", 200.0, 100.0)], padding=0.0, clearance=1.0)
    pocket = Polygon(results[0].points).buffer(1.0, join_style=2)
    b = pocket.bounds
    assert b[0] >= 2.6 - 1e-6
    assert b[2] <= gx * 42.0 - 2.6 + 1e-6


def test_empty_input_is_rejected():
    with pytest.raises(ValueError):
        nest_placed_tools([], 1.0, 0.0, 2.6)
