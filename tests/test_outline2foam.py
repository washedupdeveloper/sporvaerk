"""Spec scenarios for outline2foam (openspec/changes/m2-outline2foam spec delta)."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

import ezdxf
import pytest
import xml.etree.ElementTree as ET

REPO = Path(__file__).resolve().parents[1]
SRC = REPO / "src"


def run(*args: str, cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(SRC) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    return subprocess.run(
        [sys.executable, "-m", "outline2foam", *args],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )


def rect_svg(path: Path, w: float, h: float) -> Path:
    """A Tracefinity-shaped tool SVG: mm units, one centred <polygon>. Optional notch at w/2+5."""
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
    path.write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" width="'
        f'{w:.4f}mm" height="{h:.4f}mm" viewBox="{x0:.4f} {y0:.4f} {w:.4f} {h:.4f}">\n'
        f'  <polygon points="{coords}" fill="black" stroke="none"/>\n'
        "</svg>\n",
        encoding="utf-8",
    )
    return path


@pytest.fixture()
def three_outlines(tmp_path: Path) -> list[Path]:
    d = tmp_path / "in"
    d.mkdir()
    return [rect_svg(d / "wrench.svg", 100, 40), rect_svg(d / "screwdriver.svg", 180, 30), rect_svg(d / "socket.svg", 60, 60)]


def test_help_is_informative(tmp_path: Path) -> None:
    r = run("--help", cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    for flag in ("--drawer", "--foam", "--clearance", "--web", "--out", "--version"):
        assert flag in r.stdout


def test_drawer_sheet_is_written(tmp_path: Path, three_outlines: list[Path]) -> None:
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--foam", "30", "--clearance", "0.4", "--web", "5", "--out", str(out), *map(str, three_outlines), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert (out / "sheet.dxf").is_file()
    assert (out / "sheet.svg").is_file()
    manifest = json.loads((out / "manifest.json").read_text())
    assert len(manifest["pockets"]) == 3


def test_dxf_panel_is_drawer_size(tmp_path: Path, three_outlines: list[Path]) -> None:
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--out", str(out), *map(str, three_outlines), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    doc = ezdxf.readfile(out / "sheet.dxf")
    assert doc.header["$INSUNITS"] == 4  # millimetres
    panels = [e for e in doc.modelspace() if e.dxf.layer == "panel"]
    assert len(panels) == 1
    pts = [(p[0], p[1]) for p in panels[0].get_points()]
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    assert max(xs) - min(xs) == pytest.approx(500.0, abs=0.01)
    assert max(ys) - min(ys) == pytest.approx(400.0, abs=0.01)
    pockets = [e for e in doc.modelspace() if e.dxf.layer == "pocket"]
    assert len(pockets) == 3
    labels = [e for e in doc.modelspace() if e.dxf.layer == "label"]
    assert len(labels) == 3


def test_clearance_expands_the_pocket(tmp_path: Path) -> None:
    outline = rect_svg(tmp_path / "bar.svg", 100, 40)
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--clearance", "0.4", "--out", str(out), str(outline), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    p = json.loads((out / "manifest.json").read_text())["pockets"][0]
    assert p["width"] == pytest.approx(100.8, abs=0.01)
    assert p["height"] == pytest.approx(40.8, abs=0.01)


def test_web_is_respected(tmp_path: Path, three_outlines: list[Path]) -> None:
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--web", "5", "--out", str(out), *map(str, three_outlines), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    pockets = json.loads((out / "manifest.json").read_text())["pockets"]
    for p in pockets:
        x0, y0, x1, y1 = p["bbox"]
        assert x0 >= 5 - 1e-6 and y0 >= 5 - 1e-6 and x1 <= 495 + 1e-6 and y1 <= 395 + 1e-6
    for i, a in enumerate(pockets):
        ax0, ay0, ax1, ay1 = a["bbox"]
        for b in pockets[i + 1 :]:
            bx0, by0, bx1, by1 = b["bbox"]
            gap = max(bx0 - ax1, ax0 - bx1, by0 - ay1, ay0 - by1)
            assert gap >= 5 - 1e-6


def test_oversized_tool_is_refused_by_name(tmp_path: Path) -> None:
    big = rect_svg(tmp_path / "huge.svg", 600, 40)
    r = run("--drawer", "500x400", "--out", str(tmp_path / "sheet"), str(big), cwd=tmp_path)
    assert r.returncode != 0
    assert "huge.svg" in r.stderr
    assert "600" in r.stderr and "500" in r.stderr and "400" in r.stderr
    assert not (tmp_path / "sheet" / "sheet.dxf").exists()


def test_impossible_web_is_refused(tmp_path: Path) -> None:
    outline = rect_svg(tmp_path / "tool.svg", 100, 40)
    # 100 + 2*web must fit in 120: with web 15 the usable width is 90 and the tool cannot go in.
    r = run("--drawer", "120x120", "--web", "15", "--out", str(tmp_path / "sheet"), str(outline), cwd=tmp_path)
    assert r.returncode != 0
    assert "tool.svg" in r.stderr


def test_two_runs_agree(tmp_path: Path, three_outlines: list[Path]) -> None:
    outs = []
    for name in ("a", "b"):
        out = tmp_path / name
        r = run("--drawer", "500x400", "--out", str(out), *map(str, three_outlines), cwd=tmp_path)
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


def test_units_not_mm_are_refused(tmp_path: Path) -> None:
    bad = tmp_path / "px.svg"
    bad.write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" width="100" height="40" viewBox="0 0 100 40">\n'
        '  <polygon points="0,0 100,0 100,40 0,40" fill="black"/>\n</svg>\n',
        encoding="utf-8",
    )
    r = run("--drawer", "500x400", "--out", str(tmp_path / "s"), str(bad), cwd=tmp_path)
    assert r.returncode == 2
    assert "mm" in r.stderr


def test_print_check_rulers_are_exact(tmp_path: Path) -> None:
    outline = rect_svg(tmp_path / "bar.svg", 100, 40)
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--out", str(out), str(outline), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    root = ET.parse(out / "sheet.svg").getroot()  # our own output from the run above, not external input
    assert root.get("width") == "500mm"
    assert root.get("height") == "422mm"  # drawer 400 + the 22 mm check strip
    assert root.get("viewBox") == "0 0 500 422"
    lines = {el.get("id"): el for el in root.iter() if el.tag.endswith("line") and el.get("id")}
    for line_id, length in (("ruler-100mm", 100.0), ("ruler-3in", 76.2)):
        el = lines[line_id]
        assert float(el.get("x2")) - float(el.get("x1")) == pytest.approx(length, abs=1e-4)
        assert el.get("y1") == el.get("y2")
    text = " ".join((el.text or "") for el in root.iter() if el.tag.endswith("text"))
    assert "PRINT AT 100%" in text
    assert "100 mm" in text and "3 in" in text


def test_print_check_ruler_ticks_are_millimetre_spaced(tmp_path: Path) -> None:
    outline = rect_svg(tmp_path / "bar.svg", 100, 40)
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--out", str(out), str(outline), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    root = ET.parse(out / "sheet.svg").getroot()
    lines = {el.get("id"): el for el in root.iter() if el.tag.endswith("line") and el.get("id")}
    bar_y = lines["ruler-100mm"].get("y1")
    ticks = [
        el
        for el in root.iter()
        if el.tag.endswith("line") and not el.get("id") and el.get("x1") == el.get("x2") and el.get("y1") == bar_y
    ]
    major = sorted(float(el.get("x1")) for el in ticks if abs(abs(float(el.get("y1")) - float(el.get("y2"))) - 3.6) < 1e-3)
    minor = [el for el in ticks if abs(abs(float(el.get("y1")) - float(el.get("y2"))) - 1.8) < 1e-3]
    # the 100 mm bar: a major tick every 10 mm from 5 to 105 (11 of them), 90 one-millimetre minors
    assert major[:11] == pytest.approx([5.0 + 10.0 * k for k in range(11)], abs=1e-4)
    assert len(minor) == 90


def test_manifest_reports_page_and_rulers(tmp_path: Path) -> None:
    outline = rect_svg(tmp_path / "bar.svg", 100, 40)
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--out", str(out), str(outline), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    m = json.loads((out / "manifest.json").read_text())
    assert m["page"] == {"width": 500.0, "height": 422.0, "panel_y": 22.0, "check_strip_mm": 22.0}
    assert m["panel"] == {"width": 500.0, "height": 400.0}
    assert [r["name"] for r in m["rulers"]] == ["100 mm", "3 in"]
    assert [r["length_mm"] for r in m["rulers"]] == [100.0, 76.2]


def test_dxf_has_no_check_strip(tmp_path: Path) -> None:
    outline = rect_svg(tmp_path / "bar.svg", 100, 40)
    out = tmp_path / "sheet"
    r = run("--drawer", "500x400", "--out", str(out), str(outline), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    doc = ezdxf.readfile(out / "sheet.dxf")
    names = {layer.dxf.name for layer in doc.layers}
    assert {"panel", "pocket", "label"} <= names
    assert not any("check" in n or "ruler" in n for n in names)
    # rulers would be cut by a machine: the cut file carries no LINE entities
    assert {e.dxftype() for e in doc.modelspace()} == {"LWPOLYLINE", "TEXT"}


def test_doctype_is_refused(tmp_path: Path) -> None:
    evil = tmp_path / "doctype.svg"
    evil.write_text(
        '<?xml version="1.0"?>\n<!DOCTYPE svg [ <!ENTITY xxe SYSTEM "file:///etc/passwd"> ]>\n'
        '<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm" viewBox="0 0 10 10">'
        '<polygon points="0,0 1,0 1,1"/></svg>\n',
        encoding="utf-8",
    )
    r = run("--drawer", "500x400", "--out", str(tmp_path / "s"), str(evil), cwd=tmp_path)
    assert r.returncode == 2
    assert "DOCTYPE" in r.stderr
