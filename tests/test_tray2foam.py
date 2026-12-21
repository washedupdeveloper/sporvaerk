"""Spec scenarios for tray2foam: an outline2tray output directory -> a 1:1 shadow-foam sheet."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import ezdxf
import pytest

REPO = Path(__file__).resolve().parents[1]
SRC = REPO / "src"
sys.path.insert(0, str(SRC))

from outline2foam.outline import load_tracefinity_svg  # noqa: E402
from outline2foam.sheet import CHECK_STRIP_MM  # noqa: E402
from outline2tray.tray import build_manifest, choose_bin, pocket_svg  # noqa: E402
from tray2foam.foam import TrayError, sheet_from_tray  # noqa: E402

PLUGIN = {"id": "gridfinity", "name": "Gridfinity", "version": "1.7.6", "approval": "abc"}


def rect_svg(path: Path, w: float, h: float, hole: tuple[float, float] | None = None) -> Path:
    x0, y0 = -w / 2, -h / 2
    pts = [(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h)]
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


def make_tray(dirpath: Path, *svgs: Path, tool_depth: float = 12.0, clearance: float = 0.4, web: float = 5.0, margin: float = 2.6) -> Path:
    """Write a real outline2tray output directory (the M8 format, no CAD run)."""
    dirpath.mkdir(parents=True, exist_ok=True)
    outlines = [load_tracefinity_svg(p) for p in svgs]
    fit = choose_bin(outlines, clearance=clearance, web=web, margin=margin, tool_depth=tool_depth, min_floor=3.0)
    pocket_files = []
    for i, pocket in enumerate(fit.sheet.pockets):
        name = f"pocket-{i}.svg"
        (dirpath / name).write_text(pocket_svg(pocket), encoding="utf-8")
        pocket_files.append(name)
    manifest = build_manifest(
        fit,
        plugin=PLUGIN,
        plugin_path="/plugins/gridfinity",
        pocket_files=pocket_files,
        tool_depth=tool_depth,
        clearance=clearance,
        web=web,
        margin=margin,
    )
    (dirpath / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return dirpath


def run_cli(*args: str, cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(SRC) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    return subprocess.run(
        [sys.executable, "-m", "tray2foam", *args], cwd=cwd, env=env, capture_output=True, text=True, timeout=120
    )


def test_help_names_the_options(tmp_path: Path) -> None:
    r = run_cli("--help", cwd=tmp_path)
    assert r.returncode == 0
    for flag in ("--tray", "--out", "--foam", "--version"):
        assert flag in r.stdout


def test_sheet_panel_is_the_bin_footprint_and_pockets_are_shifted_by_the_margin(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg", tool_depth=12.0)
    tray_manifest = json.loads((tray / "manifest.json").read_text())
    outer_w, outer_d = tray_manifest["bin"]["outer_mm"]
    sheet, meta = sheet_from_tray(tray, foam=30.0)
    assert (sheet.drawer_w, sheet.drawer_h) == (outer_w, outer_d)
    assert sheet.foam == 30.0 and sheet.web == 5.0 and sheet.clearance == 0.4
    assert len(sheet.pockets) == 1
    p = sheet.pockets[0]
    tb = tray_manifest["pockets"][0]["bbox_mm"]
    margin = tray_manifest["params"]["margin_mm"]
    assert p.x == pytest.approx(tb[0] + margin, abs=1e-3)
    assert p.y == pytest.approx(tb[1] + margin, abs=1e-3)
    assert p.width == pytest.approx(tb[2] - tb[0], abs=1e-3)
    assert p.height == pytest.approx(tb[3] - tb[1], abs=1e-3)
    assert p.area == pytest.approx(tray_manifest["pockets"][0]["area_mm2"])
    assert meta["cut"] == {"tool_depth_mm": 12.0, "foam_mm": 30.0, "base_mm": 18.0}
    assert meta["tray"]["outer_mm"] == [outer_w, outer_d]


def test_pocket_stays_inside_the_panel_with_the_web(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg")
    sheet, _ = sheet_from_tray(tray, foam=30.0)
    p = sheet.pockets[0]
    assert p.x >= 5 - 1e-6 and p.y >= 5 - 1e-6
    assert p.x + p.width <= sheet.drawer_w - 5 + 1e-6
    assert p.y + p.height <= sheet.drawer_h - 5 + 1e-6


def test_cli_writes_a_sheet_and_manifest(tmp_path: Path) -> None:
    rect_svg(tmp_path / "a.svg", 60, 30)
    rect_svg(tmp_path / "b.svg", 40, 20)
    tray = make_tray(tmp_path / "tray", tmp_path / "a.svg", tmp_path / "b.svg")
    out = tmp_path / "sheet"
    r = run_cli("--tray", str(tray), "--out", str(out), "--foam", "30", cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "2 pocket(s)" in r.stdout
    m = json.loads((out / "manifest.json").read_text())
    assert m["source"] == "tray2foam"
    assert len(m["pockets"]) == 2
    assert m["cut"]["base_mm"] == pytest.approx(18.0)
    assert m["page"]["height"] == pytest.approx(m["drawer"]["height"] + CHECK_STRIP_MM)


def test_dxf_panel_is_the_bin_outer_size_in_millimetres(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg")
    out = tmp_path / "sheet"
    r = run_cli("--tray", str(tray), "--out", str(out), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    doc = ezdxf.readfile(out / "sheet.dxf")
    assert doc.header["$INSUNITS"] == 4
    panels = [e for e in doc.modelspace() if e.dxf.layer == "panel"]
    assert len(panels) == 1
    pts = [(p[0], p[1]) for p in panels[0].get_points()]
    tray_manifest = json.loads((tray / "manifest.json").read_text())
    outer_w, outer_d = tray_manifest["bin"]["outer_mm"]
    assert max(x for x, _ in pts) - min(x for x, _ in pts) == pytest.approx(outer_w, abs=0.01)
    assert max(y for _, y in pts) - min(y for _, y in pts) == pytest.approx(outer_d, abs=0.01)
    pockets = [e for e in doc.modelspace() if e.dxf.layer == "pocket"]
    assert len(pockets) == 1
    labels = [e for e in doc.modelspace() if e.dxf.layer == "label"]
    assert len(labels) == 1


def test_interior_ring_becomes_a_second_pocket_contour(tmp_path: Path) -> None:
    rect_svg(tmp_path / "wrench.svg", 80, 30, hole=(16, 10))
    tray = make_tray(tmp_path / "tray", tmp_path / "wrench.svg")
    out = tmp_path / "sheet"
    r = run_cli("--tray", str(tray), "--out", str(out), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    m = json.loads((out / "manifest.json").read_text())
    assert m["pockets"][0]["hole_count"] == 1
    doc = ezdxf.readfile(out / "sheet.dxf")
    pockets = [e for e in doc.modelspace() if e.dxf.layer == "pocket"]
    assert len(pockets) == 2  # outer ring + the hole


def test_printable_svg_carries_the_check_strip_and_rulers(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg")
    out = tmp_path / "sheet"
    r = run_cli("--tray", str(tray), "--out", str(out), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    root = ET.parse(out / "sheet.svg").getroot()  # our own output from the run above
    tray_manifest = json.loads((tray / "manifest.json").read_text())
    outer_w, outer_d = tray_manifest["bin"]["outer_mm"]
    assert float(root.get("height").removesuffix("mm")) == pytest.approx(outer_d + CHECK_STRIP_MM)
    assert float(root.get("width").removesuffix("mm")) == pytest.approx(outer_w)
    lines = {el.get("id"): el for el in root.iter() if el.tag.endswith("line") and el.get("id")}
    for line_id, length in (("ruler-100mm", 100.0), ("ruler-3in", 76.2)):
        assert float(lines[line_id].get("x2")) - float(lines[line_id].get("x1")) == pytest.approx(length, abs=1e-4)
    text = " ".join((el.text or "") for el in root.iter() if el.tag.endswith("text"))
    assert "PRINT AT 100%" in text


def test_foam_no_thicker_than_the_pocket_is_refused(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg", tool_depth=12.0)
    out = tmp_path / "sheet"
    r = run_cli("--tray", str(tray), "--out", str(out), "--foam", "12", cwd=tmp_path)
    assert r.returncode == 1
    assert "12" in r.stderr and "foam" in r.stderr.lower()
    assert not (out / "sheet.dxf").exists()


def test_a_thin_base_is_noted_on_stderr(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg", tool_depth=12.0)
    out = tmp_path / "sheet"
    r = run_cli("--tray", str(tray), "--out", str(out), "--foam", "15", cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "less than" in r.stderr and "10" in r.stderr
    assert json.loads((out / "manifest.json").read_text())["cut"]["base_mm"] == pytest.approx(3.0)


def test_a_directory_without_a_manifest_is_refused(tmp_path: Path) -> None:
    tray = tmp_path / "empty"
    tray.mkdir()
    r = run_cli("--tray", str(tray), "--out", str(tmp_path / "sheet"), cwd=tmp_path)
    assert r.returncode == 2
    assert "manifest.json" in r.stderr


def test_a_manifest_that_disagrees_with_its_pocket_svg_is_refused(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg")
    manifest = json.loads((tray / "manifest.json").read_text())
    manifest["pockets"][0]["bbox_mm"] = [0.0, 0.0, 10.0, 10.0]
    (tray / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")
    with pytest.raises(TrayError) as exc:
        sheet_from_tray(tray, foam=30.0)
    assert "does not match" in str(exc.value)


def test_out_must_not_be_the_tray_directory(tmp_path: Path) -> None:
    rect_svg(tmp_path / "pliers.svg", 100, 40)
    tray = make_tray(tmp_path / "tray", tmp_path / "pliers.svg")
    r = run_cli("--tray", str(tray), "--out", str(tray), cwd=tmp_path)
    assert r.returncode == 2
    assert "different directory" in r.stderr


def test_two_runs_agree(tmp_path: Path) -> None:
    rect_svg(tmp_path / "a.svg", 60, 30)
    rect_svg(tmp_path / "b.svg", 40, 20)
    tray = make_tray(tmp_path / "tray", tmp_path / "a.svg", tmp_path / "b.svg")
    outs = []
    for name in ("x", "y"):
        out = tmp_path / name
        r = run_cli("--tray", str(tray), "--out", str(out), cwd=tmp_path)
        assert r.returncode == 0, r.stderr
        outs.append(out)

    def fingerprint(path: Path) -> list[tuple]:
        doc = ezdxf.readfile(path)
        rows = []
        for e in doc.modelspace():
            kind = e.dxftype()
            if kind == "LWPOLYLINE":
                rows.append((e.dxf.layer, kind, tuple((round(p[0], 4), round(p[1], 4)) for p in e.get_points())))
            elif kind == "TEXT":
                rows.append((e.dxf.layer, kind, e.dxf.text, round(e.dxf.insert.x, 4), round(e.dxf.insert.y, 4)))
        return sorted(rows)

    assert fingerprint(outs[0] / "sheet.dxf") == fingerprint(outs[1] / "sheet.dxf")
