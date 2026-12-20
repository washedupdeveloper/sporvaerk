"""Headless SolidCraft proof: the example shadowbox script builds, exports STL, and the
mesh matches the parameters (watertight, bounding box, analytic volume).

Runs `solidcraft-cli run examples/shadowbox.json --out …` (the packaged v0.68.0 CLI, set in
SOLIDCRAFT_CLI or found on PATH) and checks the STL with trimesh.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
from pathlib import Path

import numpy as np
import pytest
import trimesh

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "examples" / "shadowbox.json"


def cli() -> str:
    path = os.environ.get("SOLIDCRAFT_CLI") or shutil.which("solidcraft-cli")
    if not path:
        raise RuntimeError("solidcraft-cli is not on PATH and SOLIDCRAFT_CLI is unset")
    return path


def analytic_volume(w: float, d: float, h: float, wall: float, foam_depth: float) -> float:
    """Solid box W*D*H minus the top pocket (W-2*wall) x (D-2*wall) x foam_depth."""
    return w * d * h - (w - 2 * wall) * (d - 2 * wall) * foam_depth


def section_area(mesh: trimesh.Trimesh, z: float) -> float:
    """Area of the mesh cross-section at height z: the largest loop minus the loops inside it.

    trimesh does not promise a winding for its section loops (measured: the same rectangle came
    out CW at z=5 and CCW at z=29), so magnitudes only: outer area minus every hole loop.
    """
    section = mesh.section(plane_origin=[0, 0, z], plane_normal=[0, 0, 1])
    if section is None:
        return 0.0
    areas = []
    for loop in section.discrete:
        x = loop[:, 0]
        y = loop[:, 1]
        areas.append(abs(0.5 * float(np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1)))))
    areas.sort(reverse=True)
    return areas[0] - sum(areas[1:])


def run_cli(args: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env.setdefault("DO_NOT_TRACK", "1")
    env.setdefault("SOLIDCRAFT_UPDATE_CHECK", "0")
    env.setdefault("HOME", str(cwd))
    return subprocess.run([cli(), *args], cwd=cwd, env=env, capture_output=True, text=True, timeout=300)


def test_shadowbox_script_is_the_expected_commands() -> None:
    doc = json.loads(SCRIPT.read_text())
    names = [step["command"] for step in doc["commands"]]
    assert names.count("parameters.add") == 5
    params = {s["params"]["name"] for s in doc["commands"] if s["command"] == "parameters.add"}
    assert params == {"W", "D", "H", "wall", "foam_depth"}
    assert "solid.extrude" in names and "solid.shell" not in names  # pocket is a cut extrude
    pocket = [s for s in doc["commands"] if s["command"] == "solid.extrude"][-1]["params"]
    assert pocket["operation"] == "cut" and pocket["direction"] == "negative"


def test_example_exports_a_watertight_stl_matching_the_parameters(tmp_path: Path) -> None:
    out = tmp_path / "shadowbox.stl"
    r = run_cli(["run", str(SCRIPT), "--out", str(out)], tmp_path)
    assert r.returncode == 0, r.stderr[-2000:]
    assert out.exists() and out.stat().st_size > 0

    mesh = trimesh.load(out, force="mesh")
    assert mesh.is_watertight
    assert mesh.is_volume
    assert mesh.body_count == 1

    # the drawer-size parameters: W 300, D 220, H 60, wall 3, foam_depth 30
    lo, hi = mesh.bounds
    assert hi[0] - lo[0] == pytest.approx(300.0, abs=0.01)
    assert hi[1] - lo[1] == pytest.approx(220.0, abs=0.01)
    assert hi[2] - lo[2] == pytest.approx(60.0, abs=0.01)
    assert lo[2] == pytest.approx(0.0, abs=0.01)  # sits on z=0

    expected = analytic_volume(300, 220, 60, 3, 30)  # 2,072,520 mm^3
    assert expected == pytest.approx(2072520.0)
    assert mesh.volume == pytest.approx(expected, rel=1e-4)

    # the pocket is open at the top: down the middle there is 30 mm of air before the floor
    # at z = 30, the 3 mm wall is material at z = 50, and the pocket stops at x = 147.
    # Cross-section areas say where material is: the full plate below the floor, only the
    # wall ring above it (300*220 - 294*214 = 3,084 mm^2).
    ring = 300 * 220 - 294 * 214
    assert section_area(mesh, 5.0) == pytest.approx(300 * 220, rel=1e-4)
    assert section_area(mesh, 29.0) == pytest.approx(300 * 220, rel=1e-4)
    assert section_area(mesh, 31.0) == pytest.approx(ring, rel=1e-4)
    assert section_area(mesh, 50.0) == pytest.approx(ring, rel=1e-4)
    assert section_area(mesh, 70.0) == pytest.approx(0.0, abs=1e-6)


def test_parameters_drive_the_export(tmp_path: Path) -> None:
    out = tmp_path / "wide.stl"
    r = run_cli(
        ["run", str(SCRIPT), "--param", "W=350 mm", "--param", "foam_depth=20 mm", "--out", str(out)],
        tmp_path,
    )
    assert r.returncode == 0, r.stderr[-2000:]
    mesh = trimesh.load(out, force="mesh")
    assert mesh.is_watertight
    lo, hi = mesh.bounds
    assert hi[0] - lo[0] == pytest.approx(350.0, abs=0.01)
    assert hi[1] - lo[1] == pytest.approx(220.0, abs=0.01)
    assert hi[2] - lo[2] == pytest.approx(60.0, abs=0.01)
    expected = analytic_volume(350, 220, 60, 3, 20)  # 3,147,680 mm^3
    assert expected == pytest.approx(3147680.0)
    assert mesh.volume == pytest.approx(expected, rel=1e-4)


def test_eval_reports_the_same_volume_and_bbox_as_the_mesh(tmp_path: Path) -> None:
    out = tmp_path / "shadowbox.stl"
    r = run_cli(["run", str(SCRIPT), "--out", str(out), "--json-out", str(tmp_path / "m.json")], tmp_path)
    assert r.returncode == 0, r.stderr[-2000:]
    ev = run_cli(["eval", str(SCRIPT), "--json-out", str(tmp_path / "e.json")], tmp_path)
    assert ev.returncode == 0, ev.stderr[-2000:]
    measured = json.loads((tmp_path / "e.json").read_text())
    body = measured["bodies"][0]
    assert body["closed"] is True
    assert body["faces"] == 11
    assert body["volume_mm3"] == pytest.approx(2072520.0, rel=1e-6)
    assert body["bbox"]["min"] == pytest.approx([-150.0, -110.0, 0.0], abs=1e-6)
    assert body["bbox"]["max"] == pytest.approx([150.0, 110.0, 60.0], abs=1e-6)

    mesh = trimesh.load(out, force="mesh")
    assert mesh.volume == pytest.approx(body["volume_mm3"], rel=1e-4)
