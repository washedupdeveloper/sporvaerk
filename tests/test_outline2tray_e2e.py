"""End-to-end: outline2tray drives the real SolidCraft CLI and the pinned Gridfinity plugin.

Run by `checks.e2e-outline2tray` (sandbox, no network): the plugin zip is a store path from
OUTLINE2TRAY_PLUGIN and solidcraft-cli is on PATH. Measured facts encoded here:
  - the bin is centred: outer 42*n - 0.5 mm, lip 4.1 mm above the 7-mm height units;
  - the pocket cut removes exactly sum(pocket area) * depth mm3 from the solid bin;
  - the pocket loop lands in the sketch unmirrored (its centroid matches the placed polygon);
  - the exported STL is watertight and the STEP is a real STEP file;
  - the saved .sc design re-evaluates to the same solid.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import pytest
import trimesh

REPO = Path(__file__).resolve().parents[1]
SRC = REPO / "src"


def write_tool(path: Path) -> Path:
    """An L-shaped tool in a 100 x 40 mm box (asymmetric on purpose: a mirror would show)."""
    pts = [(0, 0), (100, 0), (100, 25), (60, 25), (60, 40), (0, 40)]
    coords = " ".join(f"{x - 50:.4f},{y - 20:.4f}" for x, y in pts)
    path.write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" width="100.0000mm" height="40.0000mm" '
        'viewBox="-50.0000 -20.0000 100.0000 40.0000">\n'
        f'  <polygon points="{coords}" fill="black" stroke="none"/>\n</svg>\n',
        encoding="utf-8",
    )
    return path


def run(cmd: list[str], *, cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(SRC) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    return subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=900)


def eval_doc(cmd: list[str], *, cwd: Path, out: Path) -> dict:
    r = run([*cmd, "--json-out", str(out)], cwd=cwd)
    assert r.returncode == 0, r.stderr
    return json.loads(out.read_text(encoding="utf-8"))


@pytest.fixture(scope="module")
def built(tmp_path_factory: pytest.TempPathFactory) -> dict:
    work = tmp_path_factory.mktemp("outline2tray")
    tool = write_tool(work / "bracket.svg")
    out = work / "out"
    plugins = work / "plugins"
    r = run(
        [
            sys.executable,
            "-m",
            "outline2tray",
            "--out",
            str(out),
            "--tool-depth",
            "12",
            "--plugins-dir",
            str(plugins),
            str(tool),
        ],
        cwd=work,
    )
    assert r.returncode == 0, f"stdout={r.stdout}\nstderr={r.stderr}"
    manifest = json.loads((out / "manifest.json").read_text(encoding="utf-8"))
    return {"work": work, "out": out, "plugins": plugins, "manifest": manifest}


def test_outputs_exist(built: dict) -> None:
    out = built["out"]
    for name in ("bin.stl", "bin.step", "bin.sc", "script.json", "manifest.json", "pocket-0.svg"):
        assert (out / name).is_file(), name


def test_bin_is_the_smallest_gridfinity_bin_and_uses_the_plugin(built: dict) -> None:
    m = built["manifest"]
    assert m["plugin"]["id"] == "gridfinity"
    assert m["bin"]["cells"] == [2, 3]  # 100.8 x 40.8 buffered, rotated 90 degrees
    assert m["pockets"][0]["rotation_deg"] == 90
    script = json.loads((built["out"] / "script.json").read_text(encoding="utf-8"))
    assert script["commands"][0]["command"] == "plugin.run"
    assert script["commands"][0]["params"]["entry"] == "bin"
    assert script["commands"][0]["params"]["params"]["inside"] == "Solid (for custom cutouts)"


def test_stl_is_watertight_and_centred_on_the_bin_outer_size(built: dict) -> None:
    m = built["manifest"]
    mesh = trimesh.load(built["out"] / "bin.stl", force="mesh")
    assert mesh.is_watertight
    w, d = m["bin"]["outer_mm"]
    h = m["bin"]["height_mm"]
    assert mesh.extents[0] == pytest.approx(w, abs=0.01)
    assert mesh.extents[1] == pytest.approx(d, abs=0.01)
    assert mesh.extents[2] == pytest.approx(h + 4.1, abs=0.01)  # stacking lip above the units
    assert mesh.bounds[0][0] == pytest.approx(-w / 2, abs=0.01)
    assert mesh.bounds[0][1] == pytest.approx(-d / 2, abs=0.01)
    assert mesh.bounds[1][0] == pytest.approx(w / 2, abs=0.01)
    assert mesh.bounds[1][1] == pytest.approx(d / 2, abs=0.01)


def test_pocket_cut_removes_area_times_depth_from_the_solid_bin(built: dict) -> None:
    out, work = built["out"], built["work"]
    m = built["manifest"]
    depth = m["params"]["tool_depth_mm"]
    script = json.loads((out / "script.json").read_text(encoding="utf-8"))
    bin_only = work / "bin_only.json"
    bin_only.write_text(json.dumps({"commands": [script["commands"][0]]}), encoding="utf-8")
    doc = eval_doc(
        [
            "solidcraft-cli",
            "--plugins-dir",
            str(built["plugins"]),
            "--keep-plugin-approvals",
            "eval",
            str(bin_only),
        ],
        cwd=out,
        out=work / "bin_only_eval.json",
    )
    v_bin = float(doc["total"]["volume_mm3"])
    design = eval_doc(["solidcraft-cli", "eval", str(out / "bin.sc")], cwd=work, out=work / "design_eval.json")
    v_design = float(design["total"]["volume_mm3"])
    removed = sum(p["area_mm2"] for p in m["pockets"]) * depth
    assert v_bin - v_design == pytest.approx(removed, abs=0.05)
    assert v_design < v_bin - 1000  # the pocket is really there


def test_pocket_loop_is_not_mirrored(built: dict) -> None:
    """insert_svg flips SVG y to a y-up sketch: pocket_svg negates y so the loop matches."""
    out = built["out"]
    svg = out / "pocket-0.svg"
    # Expected centroid of the polygon as written back into CAD coordinates (negate svg y).
    root = ET.fromstring(svg.read_text(encoding="utf-8"))  # our own generator output, no DTD
    poly = [c for c in root if c.tag.endswith("polygon")][0]
    pts = [tuple(float(v) for v in tok.split(",")) for tok in poly.get("points").split()]
    cad = [(x, -y) for x, y in pts]
    a = cx = cy = 0.0
    for (x0, y0), (x1, y1) in zip(cad, cad[1:] + cad[:1]):
        cross = x0 * y1 - x1 * y0
        a += cross
        cx += (x0 + x1) * cross
        cy += (y0 + y1) * cross
    a *= 0.5
    cx, cy = cx / (6 * a), cy / (6 * a)

    probe = built["work"] / "probe_insert.json"
    probe.write_text(
        json.dumps(
            {
                "commands": [
                    {"command": "sketch.create", "params": {"plane": "XY", "name": "P"}},
                    {
                        "command": "sketch.insert_svg",
                        "params": {"path": str(svg), "align": "center", "at": [0, 0]},
                    },
                    {"command": "sketch.finish", "params": {}},
                    {"command": "solid.extrude", "params": {"distance": "5 mm", "operation": "new", "name": "Probe"}},
                ]
            }
        ),
        encoding="utf-8",
    )
    doc = eval_doc(
        ["solidcraft-cli", "eval", str(probe)],
        cwd=built["work"],
        out=built["work"] / "probe_insert_eval.json",
    )
    com = doc["bodies"][0]["center_of_mass"]
    assert com[0] == pytest.approx(cx, abs=0.05)
    assert com[1] == pytest.approx(cy, abs=0.05)


def test_step_export_is_a_step_file(built: dict) -> None:
    head = (built["out"] / "bin.step").read_text(encoding="utf-8", errors="replace")[:40]
    assert head.lstrip().startswith("ISO-10303-21")
