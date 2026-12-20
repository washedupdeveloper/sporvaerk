"""Spec scenarios for the RealityScan scan handoff (openspec change m7a-scan-handoff)."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

import pytest
import trimesh

REPO = Path(__file__).resolve().parents[1]
SRC = REPO / "src"


def run(*args: str, cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(SRC) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    return subprocess.run(
        [sys.executable, "-m", "meshcheck", *args],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )


def box(drop_face: bool = False) -> trimesh.Trimesh:
    """A 120 x 30 x 12.5 mm box in metres; optionally one triangle short (an open mesh)."""
    mesh = trimesh.creation.box(extents=(0.12, 0.03, 0.0125))
    if drop_face:
        mesh = trimesh.Trimesh(vertices=mesh.vertices, faces=mesh.faces[:-1], process=False)
    return mesh


def write_scan(root: Path, *, scale: dict | None = ..., drop_face: bool = False) -> Path:
    scan = root / "bahco-4130"
    (scan / "mesh").mkdir(parents=True)
    (scan / "photos").mkdir()
    box(drop_face).export(scan / "mesh" / "model.obj")
    if scale is not ...:
        meta: dict = {"name": "bahco-4130", "photos": 5}
        if scale is not None:
            meta["scale"] = scale
        (scan / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    return scan


def test_watertight_box_reports_millimetres(tmp_path: Path) -> None:
    mesh = tmp_path / "model.obj"
    box().export(mesh)
    r = run(str(mesh), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "triangles: 12" in r.stdout
    assert "watertight: yes" in r.stdout
    assert "bbox_mm: 120.00 x 30.00 x 12.50" in r.stdout


def test_unit_mm_reads_millimetres(tmp_path: Path) -> None:
    mesh = tmp_path / "model.stl"
    trimesh.creation.box(extents=(120.0, 30.0, 12.5)).export(mesh)
    r = run(str(mesh), "--unit", "mm", cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "bbox_mm: 120.00 x 30.00 x 12.50" in r.stdout


def test_open_mesh_is_not_watertight(tmp_path: Path) -> None:
    scan = write_scan(tmp_path, scale={"kind": "typed_distance", "mm": 120}, drop_face=True)
    r = run(str(scan), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "watertight: no" in r.stdout


def test_scan_directory_prints_the_scale_record(tmp_path: Path) -> None:
    scan = write_scan(
        tmp_path,
        scale={"kind": "typed_distance", "mm": 120.0, "note": "overall length, Bahco 4130/4131"},
    )
    r = run(str(scan), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "watertight: yes" in r.stdout
    assert "scale: typed_distance 120 mm - overall length, Bahco 4130/4131" in r.stdout


def test_scale_bar_is_accepted(tmp_path: Path) -> None:
    scan = write_scan(tmp_path, scale={"kind": "scale_bar", "mm": 100})
    r = run(str(scan), cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    assert "scale: scale_bar 100 mm" in r.stdout


def test_scan_directory_without_scale_is_refused(tmp_path: Path) -> None:
    scan = write_scan(tmp_path, scale=None)
    r = run(str(scan), cwd=tmp_path)
    assert r.returncode == 2
    assert "meta.json" in r.stderr and "scale" in r.stderr


def test_scan_directory_with_invalid_scale_is_refused(tmp_path: Path) -> None:
    scan = write_scan(tmp_path, scale={"kind": "typed_distance", "mm": 0})
    r = run(str(scan), cwd=tmp_path)
    assert r.returncode == 2
    assert "scale.mm" in r.stderr


def test_scan_directory_without_meta_is_refused(tmp_path: Path) -> None:
    scan = write_scan(tmp_path, scale=...)
    r = run(str(scan), cwd=tmp_path)
    assert r.returncode == 2
    assert "meta.json" in r.stderr


def test_json_output_carries_the_measurements(tmp_path: Path) -> None:
    scan = write_scan(tmp_path, scale={"kind": "typed_distance", "mm": 120})
    r = run(str(scan), "--json", cwd=tmp_path)
    assert r.returncode == 0, r.stderr
    doc = json.loads(r.stdout)
    assert doc["triangles"] == 12
    assert doc["watertight"] is True
    assert doc["vertices"] > 0
    assert doc["bbox_mm"] == pytest.approx([120.0, 30.0, 12.5], abs=0.01)
    assert doc["scale"]["kind"] == "typed_distance"
    assert doc["scale"]["mm"] == 120.0


def test_missing_path_is_refused(tmp_path: Path) -> None:
    r = run(str(tmp_path / "nope.obj"), cwd=tmp_path)
    assert r.returncode == 2
    assert "nope.obj" in r.stderr


def test_help_names_the_options() -> None:
    r = run("--help", cwd=REPO)
    assert r.returncode == 0
    assert "--unit" in r.stdout and "--json" in r.stdout
