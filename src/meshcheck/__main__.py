"""mesh-check CLI: measurements of a RealityScan mesh (watertight?, bbox in mm, triangles)."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import trimesh

PROG = "mesh-check"
VERSION = "0.1.0"
MESH_SUFFIXES = (".obj", ".stl", ".ply", ".glb", ".gltf", ".3mf")
SCALE_KINDS = ("typed_distance", "scale_bar")


class CheckError(Exception):
    """Input or scale-record problem, reported on stderr (exit 2)."""


def load_meta(scan_dir: Path) -> dict:
    meta_path = scan_dir / "meta.json"
    try:
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise CheckError(
            f"{meta_path}: missing; a scan folder needs meta.json with a scale record"
        ) from None
    except (OSError, json.JSONDecodeError) as exc:
        raise CheckError(f"{meta_path}: {exc}") from exc
    if not isinstance(meta, dict):
        raise CheckError(f"{meta_path}: expected a JSON object")
    scale = meta.get("scale")
    if not isinstance(scale, dict):
        raise CheckError(
            f"{meta_path}: no \"scale\" object; record the typed distance or the scale bar"
        )
    kind = scale.get("kind")
    if kind not in SCALE_KINDS:
        raise CheckError(
            f"{meta_path}: scale.kind must be one of {', '.join(SCALE_KINDS)}, got {kind!r}"
        )
    mm = scale.get("mm")
    if isinstance(mm, bool) or not isinstance(mm, (int, float)) or mm <= 0:
        raise CheckError(f"{meta_path}: scale.mm must be a positive number of millimetres, got {mm!r}")
    return meta


def find_mesh(scan_dir: Path) -> Path:
    mesh_dir = scan_dir / "mesh"
    if not mesh_dir.is_dir():
        raise CheckError(f"{scan_dir}: no mesh/ directory")
    found = sorted(
        p for p in mesh_dir.iterdir() if p.is_file() and p.suffix.lower() in MESH_SUFFIXES
    )
    if not found:
        raise CheckError(f"{mesh_dir}: no mesh file ({', '.join(MESH_SUFFIXES)})")
    if len(found) > 1:
        raise CheckError(f"{mesh_dir}: more than one mesh file; name one with \"mesh\" in meta.json")
    return found[0]


def measure(mesh_path: Path, unit: str) -> dict:
    try:
        mesh = trimesh.load(mesh_path, force="mesh")
    except Exception as exc:  # trimesh raises a variety of reader errors
        raise CheckError(f"{mesh_path}: cannot read a mesh: {exc}") from exc
    if not isinstance(mesh, trimesh.Trimesh):
        raise CheckError(f"{mesh_path}: not a triangle mesh")
    factor = 1000.0 if unit == "m" else 1.0
    extents = mesh.extents * factor
    return {
        "mesh": str(mesh_path),
        "vertices": int(len(mesh.vertices)),
        "triangles": int(len(mesh.faces)),
        "watertight": bool(mesh.is_watertight),
        "bbox_mm": [round(float(x), 4) for x in extents],
    }


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog=PROG,
        description="Measure an exported scan mesh: watertight?, bounding box in mm, triangle count.",
        epilog=(
            "PATH is a mesh file (.obj/.stl/.ply/.glb/.gltf/.3mf) or a scan directory "
            "(mesh/ plus meta.json with the scale record, docs/usage-realityscan.md). "
            "Exit codes: 0 ok, 2 bad usage, input or scale record."
        ),
    )
    p.add_argument("--version", action="version", version=f"{PROG} {VERSION}")
    p.add_argument("path", metavar="PATH", help="mesh file or scan directory")
    p.add_argument(
        "--unit",
        choices=("m", "mm"),
        default="m",
        help="unit of the mesh coordinates (default: m, RealityScan's after a typed distance in metres)",
    )
    p.add_argument("--json", action="store_true", help="print one JSON object")
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    path = Path(args.path)
    try:
        if path.is_dir():
            meta = load_meta(path)
            named = meta.get("mesh")
            if named:
                mesh_path = path / str(named)
                if not mesh_path.is_file():
                    raise CheckError(f"{path / 'meta.json'}: mesh {named!r} does not exist")
            else:
                mesh_path = find_mesh(path)
            result = measure(mesh_path, args.unit)
            scale = meta["scale"]
            result["scale"] = {"kind": scale["kind"], "mm": float(scale["mm"])}
            note = scale.get("note")
            if isinstance(note, str) and note:
                result["scale"]["note"] = note
        elif path.is_file():
            result = measure(path, args.unit)
        else:
            raise CheckError(f"{path}: no such mesh file or scan directory")
    except CheckError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(result, sort_keys=True))
        return 0

    print(f"mesh: {result['mesh']}")
    print(f"vertices: {result['vertices']}")
    print(f"triangles: {result['triangles']}")
    print(f"watertight: {'yes' if result['watertight'] else 'no'}")
    x, y, z = result["bbox_mm"]
    print(f"bbox_mm: {x:.2f} x {y:.2f} x {z:.2f}")
    scale = result.get("scale")
    if scale:
        line = f"scale: {scale['kind']} {scale['mm']:g} mm"
        if scale.get("note"):
            line += f" - {scale['note']}"
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
