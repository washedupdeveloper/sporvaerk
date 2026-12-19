"""Spec scenarios for the drawer layout planner (openspec change m4-drawer-layout)."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[1]
SRC = REPO / "src"


def run(module: str, *args: str, cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(SRC) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    return subprocess.run(
        [sys.executable, "-m", module, *args],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )


def rect_points(w: float, h: float) -> list[dict[str, float]]:
    x0, y0 = -w / 2, -h / 2
    return [
        {"x": x0, "y": y0},
        {"x": x0 + w, "y": y0},
        {"x": x0 + w, "y": y0 + h},
        {"x": x0, "y": y0 + h},
    ]


def write_storage(root: Path, tools: dict[str, tuple[str, float, float]], user: str = "user-1") -> Path:
    """A Tracefinity-shaped storage tree: <root>/storage/<user>/tools.json."""
    user_dir = root / "storage" / user
    user_dir.mkdir(parents=True, exist_ok=True)
    data = {
        tid: {
            "id": tid,
            "name": name,
            "points": rect_points(w, h),
            "finger_holes": [],
            "interior_rings": [],
            "smoothed": True,
            "smooth_level": 0.5,
            "tags": [],
            "project_ids": [],
        }
        for tid, (name, w, h) in tools.items()
    }
    (user_dir / "tools.json").write_text(json.dumps(data), encoding="utf-8")
    return root


THREE = {
    "t-wrench": ("wrench", 100.0, 40.0),
    "t-screwdriver": ("screwdriver", 180.0, 30.0),
    "t-socket": ("socket", 60.0, 60.0),
}


@pytest.fixture()
def storage(tmp_path: Path) -> Path:
    return write_storage(tmp_path / "tfdata", THREE)


def rect_svg(path: Path, w: float, h: float) -> Path:
    x0, y0 = -w / 2, -h / 2
    pts = " ".join(f"{x:.4f},{y:.4f}" for x, y in [(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h)])
    path.write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.4f}mm" height="{h:.4f}mm" viewBox="{x0:.4f} {y0:.4f} {w:.4f} {h:.4f}">\n'
        f'  <polygon points="{pts}" fill="black" stroke="none"/>\n</svg>\n',
        encoding="utf-8",
    )
    return path


def test_help_names_the_planned_flags(tmp_path: Path) -> None:
    r = run("layout", "--help", cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    for flag in ("--drawer", "--tools", "--select", "--bin", "--sheet-max", "--foam", "--out", "--sheet-out", "--check"):
        assert flag in r.stdout


def test_layout_for_a_500x400x60_drawer(tmp_path: Path, storage: Path) -> None:
    out = tmp_path / "layout.json"
    sheet_dir = tmp_path / "sheet"
    r = run(
        "layout",
        "--drawer", "500x400x60",
        "--tools", str(storage),
        "--bin", "screwdriver",
        "--out", str(out),
        "--sheet-out", str(sheet_dir),
        cwd=tmp_path,
    )
    assert r.returncode == 0, r.stderr
    doc = json.loads(out.read_text())

    # drawer / schema
    assert doc["schema"] == "toolgrid-layout/1"
    assert doc["units"] == "mm"
    assert doc["drawer"] == {"width": 500.0, "height": 400.0, "depth": 60.0}
    assert doc["gridfinity"] == {"unit_mm": 42.0}

    # the bin from the 180 x 30 mm screwdriver: ceil((180+0.8+4)/42)=5 cols, 1 row at the top
    assert len(doc["bins"]) == 1
    b = doc["bins"][0]
    assert (b["tool_id"], b["tool"], b["col"], b["row"], b["cols"], b["rows"]) == ("t-screwdriver", "screwdriver", 0, 0, 5, 1)
    assert (b["x_mm"], b["y_mm"]) == (0.0, 358.0)  # 400 - 42
    assert doc["bin_zone"] == {"rows": 1, "height_mm": 42.0}

    # foam panel is the full width below the bin band, with the other two tools as pockets
    foam = doc["foam"]
    assert foam["panel"] == {"x": 0.0, "y": 0.0, "width": 500.0, "height": 358.0}
    assert foam["pocket_count"] == 2
    assert sorted(foam["tool_names"]) == ["socket", "wrench"]
    assert len(foam["pockets"]) == 2
    for p in foam["pockets"]:
        assert p["x"] >= 5 and p["y"] >= 5
        assert p["x"] + p["width"] <= 500 - 5 + 1e-6
        assert p["y"] + p["height"] <= 358 - 5 + 1e-6

    # the M2 sheet was written next to the JSON
    manifest = json.loads((sheet_dir / "manifest.json").read_text())
    assert len(manifest["pockets"]) == foam["pocket_count"]
    assert (sheet_dir / "sheet.dxf").is_file() and (sheet_dir / "sheet.svg").is_file()

    # the JSON validates against the documented schema
    r = run("layout", "--check", str(out), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "valid layout" in r.stdout


def test_foam_part_feeds_outline2foam(tmp_path: Path, storage: Path) -> None:
    out = tmp_path / "layout.json"
    r = run("layout", "--drawer", "500x400x60", "--tools", str(storage), "--bin", "screwdriver", "--out", str(out), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    foam = json.loads(out.read_text())["foam"]
    pw, ph = foam["panel"]["width"], foam["panel"]["height"]

    svgs = [
        rect_svg(tmp_path / "wrench.svg", 100.0, 40.0),
        rect_svg(tmp_path / "socket.svg", 60.0, 60.0),
    ]
    sheet = tmp_path / "m2"
    r = run(
        "outline2foam",
        "--drawer", f"{pw:g}x{ph:g}",
        "--foam", str(foam["foam_mm"]),
        "--clearance", str(foam["clearance_mm"]),
        "--web", str(foam["web_mm"]),
        "--out", str(sheet),
        *map(str, svgs),
        cwd=tmp_path,
    )
    assert r.returncode == 0, r.stderr
    m2 = json.loads((sheet / "manifest.json").read_text())
    assert len(m2["pockets"]) == foam["pocket_count"]


def test_layout_is_deterministic(tmp_path: Path, storage: Path) -> None:
    outs = []
    for name in ("a.json", "b.json"):
        r = run("layout", "--drawer", "500x400x60", "--tools", str(storage), "--bin", "screwdriver", "--out", str(tmp_path / name), cwd=tmp_path)
        assert r.returncode == 0, r.stderr
        outs.append((tmp_path / name).read_text())
    assert outs[0] == outs[1]


def test_drawer_too_small_for_bins_is_refused_by_name(tmp_path: Path, storage: Path) -> None:
    r = run("layout", "--drawer", "500x40x60", "--tools", str(storage), "--bin", "screwdriver", "--out", str(tmp_path / "l.json"), cwd=tmp_path)
    assert r.returncode == 1
    assert "drawer 500x40" in r.stderr
    assert "screwdriver" in r.stderr
    assert "too small" in r.stderr
    assert not (tmp_path / "l.json").exists()


def test_foam_panel_beyond_sheet_max_is_refused(tmp_path: Path, storage: Path) -> None:
    r = run(
        "layout", "--drawer", "500x400x60", "--tools", str(storage), "--bin", "screwdriver",
        "--sheet-max", "400x300", "--out", str(tmp_path / "l.json"), cwd=tmp_path,
    )
    assert r.returncode == 1
    assert "500 x 358" in r.stderr and "400 x 300" in r.stderr
    assert "sheet-max" in r.stderr
    assert not (tmp_path / "l.json").exists()


def test_foam_thicker_than_drawer_depth_is_refused(tmp_path: Path, storage: Path) -> None:
    r = run("layout", "--drawer", "500x400x20", "--tools", str(storage), "--bin", "screwdriver", "--foam", "30", "--out", str(tmp_path / "l.json"), cwd=tmp_path)
    assert r.returncode == 1
    assert "foam 30 mm" in r.stderr and "drawer depth 20 mm" in r.stderr


def test_unknown_bin_tool_is_refused_with_the_available_names(tmp_path: Path, storage: Path) -> None:
    r = run("layout", "--drawer", "500x400x60", "--tools", str(storage), "--bin", "nope", "--out", str(tmp_path / "l.json"), cwd=tmp_path)
    assert r.returncode == 2
    assert "nope" in r.stderr
    assert "wrench" in r.stderr and "screwdriver" in r.stderr


def test_select_limits_the_tools(tmp_path: Path, storage: Path) -> None:
    r = run(
        "layout", "--drawer", "500x400x60", "--tools", str(storage),
        "--select", "wrench", "--select", "socket", "--out", str(tmp_path / "l.json"), cwd=tmp_path,
    )
    assert r.returncode == 0, r.stderr
    doc = json.loads((tmp_path / "l.json").read_text())
    assert doc["bins"] == []
    assert doc["bin_zone"] is None
    assert doc["foam"]["panel"] == {"x": 0.0, "y": 0.0, "width": 500.0, "height": 400.0}
    assert doc["foam"]["pocket_count"] == 2
    assert sorted(doc["foam"]["tool_names"]) == ["socket", "wrench"]


def test_tools_path_accepts_data_dir_user_dir_and_file(tmp_path: Path, storage: Path) -> None:
    user_dir = storage / "storage" / "user-1"
    for path in (storage, storage / "storage", user_dir, user_dir / "tools.json"):
        r = run("layout", "--drawer", "500x400x60", "--tools", str(path), "--select", "wrench", "--out", str(tmp_path / "l.json"), cwd=tmp_path)
        assert r.returncode == 0, f"{path}: {r.stderr}"


def test_several_user_libraries_are_refused_by_name(tmp_path: Path) -> None:
    root = write_storage(tmp_path / "tfdata", THREE, user="alice")
    write_storage(tmp_path / "tfdata", {"t-other": ("pliers", 80.0, 30.0)}, user="bob")
    r = run("layout", "--drawer", "500x400x60", "--tools", str(root), "--out", str(tmp_path / "l.json"), cwd=tmp_path)
    assert r.returncode == 2
    assert "alice" in r.stderr and "bob" in r.stderr


def test_check_rejects_a_corrupted_layout(tmp_path: Path, storage: Path) -> None:
    out = tmp_path / "layout.json"
    r = run("layout", "--drawer", "500x400x60", "--tools", str(storage), "--bin", "screwdriver", "--out", str(out), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    doc = json.loads(out.read_text())

    bad = json.loads(json.dumps(doc))
    bad["foam"]["pocket_count"] = 99
    (tmp_path / "bad1.json").write_text(json.dumps(bad))
    r = run("layout", "--check", str(tmp_path / "bad1.json"), cwd=tmp_path)
    assert r.returncode == 2
    assert "pocket_count" in r.stderr

    bad = json.loads(json.dumps(doc))
    del bad["drawer"]
    (tmp_path / "bad2.json").write_text(json.dumps(bad))
    r = run("layout", "--check", str(tmp_path / "bad2.json"), cwd=tmp_path)
    assert r.returncode == 2
    assert "drawer" in r.stderr

    bad = json.loads(json.dumps(doc))
    bad["bins"][0]["col"] = 20
    (tmp_path / "bad3.json").write_text(json.dumps(bad))
    r = run("layout", "--check", str(tmp_path / "bad3.json"), cwd=tmp_path)
    assert r.returncode == 2
    assert "exceeds the drawer width" in r.stderr
