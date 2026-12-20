"""Spec scenarios for outline2tray (openspec change m8-outline2tray), without SolidCraft."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[1]
SRC = REPO / "src"
sys.path.insert(0, str(SRC))

from outline2foam.outline import load_tracefinity_svg  # noqa: E402
from outline2tray.tray import (  # noqa: E402
    GRID_CELL,
    GRID_GAP,
    PLUGIN_CLEARANCE,
    TrayError,
    build_manifest,
    build_script,
    choose_bin,
    height_units,
    pocket_svg,
)


def rect_svg(path: Path, w: float, h: float, hole: tuple[float, float] | None = None) -> Path:
    """A Tracefinity-shaped tool SVG: mm units, one centred <polygon>, optional inner ring."""
    x0, y0 = -w / 2, -h / 2
    notch = 5.0
    pts = [
        (x0, y0),
        (x0 + w, y0),
        (x0 + w, y0 + h),
        (x0 + w / 2 + notch, y0 + h),
        (x0 + w / 2, y0 + h - notch),
        (x0 + w / 2 - notch, y0 + h),
        (x0, y0 + h),
    ]
    coords = " ".join(f"{x:.4f},{y:.4f}" for x, y in pts)
    body = f'  <polygon points="{coords}" fill="black" stroke="none"/>\n'
    if hole is not None:
        hw, hh = hole
        hole_pts = f"{-hw / 2},{y0 + 6} {hw / 2},{y0 + 6} {hw / 2},{y0 + 6 + hh} {-hw / 2},{y0 + 6 + hh}"
        body += f'  <polygon points="{hole_pts}" fill="white" stroke="none"/>\n'
    path.write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.4f}mm" height="{h:.4f}mm" '
        f'viewBox="{x0:.4f} {y0:.4f} {w:.4f} {h:.4f}">\n{body}</svg>\n',
        encoding="utf-8",
    )
    return path


def run_cli(*args: str, cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(SRC) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    env.pop("OUTLINE2TRAY_PLUGIN", None)
    return subprocess.run(
        [sys.executable, "-m", "outline2tray", *args],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )


def fit_for(tmp_path: Path, *svgs: str, **kw) -> object:
    outlines = [load_tracefinity_svg(tmp_path / s) for s in svgs]
    params = dict(clearance=0.4, web=5.0, margin=2.6, tool_depth=12.0, min_floor=3.0)
    params.update(kw)
    return choose_bin(outlines, **params)


def test_help_names_the_options(tmp_path: Path) -> None:
    r = run_cli("--help", cwd=tmp_path)
    assert r.returncode == 0
    for flag in ("--out", "--tool-depth", "--min-floor", "--clearance", "--web", "--margin", "--cells", "--plugin"):
        assert flag in r.stdout


def test_smallest_bin_is_chosen_and_rotated_to_fit(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    fit = fit_for(tmp_path, "pliers.svg")
    # 100.8 x 40.8 buffered needs 2 x 3 cells (2 across, 3 deep) with the outline rotated 90 deg.
    assert fit.cells == (2, 3)
    assert [p.rotation for p in fit.sheet.pockets] == [90]
    outer_w, outer_d = fit.outer_mm
    assert outer_w == GRID_CELL * 2 - GRID_GAP
    assert outer_d == GRID_CELL * 3 - GRID_GAP


def test_two_tools_share_one_bin(tmp_path: Path) -> None:
    rect_svg(tmp_path / "a.svg", 60, 30)
    rect_svg(tmp_path / "b.svg", 60, 30)
    fit = fit_for(tmp_path, "a.svg", "b.svg")
    assert len(fit.sheet.pockets) == 2
    assert fit.cells[0] * fit.cells[1] <= 12


def test_height_units_cover_depth_plus_floor() -> None:
    assert height_units(12, 3) == 3  # 15 mm -> 3 units (21 mm)
    assert height_units(20, 3) == 4  # 23 mm -> 4 units
    assert height_units(4, 3) == 2  # two units is the plugin's minimum
    with pytest.raises(TrayError):
        height_units(140, 3)  # > 20 units
    with pytest.raises(TrayError):
        height_units(0, 3)


def test_script_shape_places_a_centred_solid_bin_and_cuts_the_pocket(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 60, 20)
    fit = fit_for(tmp_path, "pliers.svg", cells=(3, 1), tool_depth=12.0)
    script = build_script(
        fit,
        plugin_path="/plugins/gridfinity",
        plugin_approval="abc123",
        pocket_files=["pocket-0.svg"],
        tool_depth=12.0,
    )
    cmds = script["commands"]
    assert cmds[0]["command"] == "plugin.run"
    p = cmds[0]["params"]
    assert p["path"] == "/plugins/gridfinity"
    assert p["approval"] == "abc123"
    assert p["entry"] == "bin"
    bp = p["params"]
    bw, bd = fit.outer_mm
    assert bp["width"] == 3 and bp["depth"] == 1 and bp["height"] == 3
    assert bp["inside"] == "Solid (for custom cutouts)"
    assert bp["stacking_lip"] is True and bp["holes_magnet"] is False
    assert bp["placement"] == "At the position"
    assert bp["position_x"] == pytest.approx(-bw / 2 - PLUGIN_CLEARANCE)
    assert bp["position_y"] == pytest.approx(-bd / 2 - PLUGIN_CLEARANCE)
    kinds = [c["command"] for c in cmds]
    assert kinds == ["plugin.run", "sketch.create", "sketch.insert_svg", "sketch.finish", "solid.extrude"]
    sketch = cmds[1]["params"]
    assert sketch["plane"] == "XY" and sketch["offset"] == f"{fit.units * 7:g} mm"
    ins = cmds[2]["params"]
    assert ins["path"] == "pocket-0.svg"
    assert ins["align"] == "center"
    assert ins["at"] == [pytest.approx(ins["at"][0]), pytest.approx(ins["at"][1])]
    cut = cmds[4]["params"]
    assert cut["direction"] == "negative" and cut["operation"] == "cut"
    assert cut["distance"] == "12 mm"


def test_pocket_svg_viewbox_encloses_the_geometry(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 60, 20)
    fit = fit_for(tmp_path, "pliers.svg", cells=(3, 1))
    svg = pocket_svg(fit.sheet.pockets[0])
    # Parsed here is our own generator's output (no DTD, no external input): the stdlib parser
    # is enough; the untrusted Tracefinity SVG is read by outline2foam's guarded loader.
    root = ET.fromstring(svg)
    vb = [float(v) for v in root.get("viewBox").split()]
    assert root.get("width").endswith("mm") and root.get("height").endswith("mm")
    polys = [c for c in root if c.tag.endswith("polygon")]
    assert len(polys) == 1
    xs, ys = [], []
    for token in polys[0].get("points").split():
        x, y = (float(v) for v in token.split(","))
        xs.append(x)
        ys.append(y)
    assert vb[0] <= min(xs) and min(xs) >= vb[0]
    assert vb[1] <= min(ys) and min(ys) >= vb[1]
    assert max(xs) <= vb[0] + vb[2] and max(ys) <= vb[1] + vb[3]
    # padded, not touching the viewBox (insert_svg clips to it)
    assert min(xs) > vb[0] and max(xs) < vb[0] + vb[2]


def test_interior_ring_becomes_a_white_polygon(tmp_path: Path) -> None:
    rect_svg(tmp_path / "wrench.svg", 80, 30, hole=(16, 10))
    fit = fit_for(tmp_path, "wrench.svg")
    pocket = fit.sheet.pockets[0]
    assert len(pocket.holes) == 1
    svg = pocket_svg(pocket)
    root = ET.fromstring(svg)
    polys = [c for c in root if c.tag.endswith("polygon")]
    assert len(polys) == 2
    assert polys[0].get("fill") == "black" and polys[1].get("fill") == "white"


def test_manifest_records_the_bin_plugin_params_and_pockets(tmp_path: Path) -> None:
    rect_svg(tmp_path / "a.svg", 60, 30)
    rect_svg(tmp_path / "b.svg", 40, 20, hole=(10, 6))
    fit = fit_for(tmp_path, "a.svg", "b.svg")
    files = [f"pocket-{i}.svg" for i in range(len(fit.sheet.pockets))]
    manifest = build_manifest(
        fit,
        plugin={"id": "gridfinity", "name": "Gridfinity", "version": "1.7.6", "approval": "abc"},
        plugin_path="/plugins/gridfinity",
        pocket_files=files,
        tool_depth=12.0,
        clearance=0.4,
        web=5.0,
        margin=2.6,
    )
    assert manifest["bin"]["cells"] == list(fit.cells)
    assert manifest["bin"]["height_units"] == 3
    assert manifest["bin"]["inside"] == "Solid (for custom cutouts)"
    assert manifest["plugin"]["id"] == "gridfinity" and manifest["plugin"]["version"] == "1.7.6"
    assert manifest["params"]["tool_depth_mm"] == 12.0
    assert len(manifest["pockets"]) == 2
    assert manifest["pockets"][1]["hole_count"] == 1
    assert all(p["area_mm2"] > 0 for p in manifest["pockets"])
    json.dumps(manifest)  # serialisable


def test_a_tool_too_large_for_a_forced_bin_is_refused(tmp_path: Path) -> None:
    rect_svg(tmp_path / "big.svg", 200, 80)
    with pytest.raises(TrayError) as exc:
        fit_for(tmp_path, "big.svg", cells=(1, 1))
    assert "1x1" in str(exc.value) or "cannot" in str(exc.value).lower() or "larger than" in str(exc.value).lower()


def test_cli_refuses_a_non_tracefinity_svg_with_exit_2(tmp_path: Path) -> None:
    bad = tmp_path / "bad.svg"
    bad.write_text('<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><polygon points="0,0 1,0 1,1"/></svg>', encoding="utf-8")
    r = run_cli("--out", str(tmp_path / "out"), "--tool-depth", "10", str(bad), cwd=tmp_path)
    assert r.returncode == 2
    assert "mm" in r.stderr


def test_cli_refuses_without_a_plugin_with_exit_2(tmp_path: Path) -> None:
    rect_svg(tmp_path / "tool.svg", 40, 20)
    r = run_cli("--out", str(tmp_path / "out"), "--tool-depth", "10", str(tmp_path / "tool.svg"), cwd=tmp_path)
    assert r.returncode == 2
    assert "OUTLINE2TRAY_PLUGIN" in r.stderr
