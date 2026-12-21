"""Pure logic for tray2foam: an outline2tray output directory becomes a shadow-foam cut sheet.

The tray placed its pockets inside the bin's interior (the outer size less the lip margin on
each side) and wrote every placed pocket as `pocket-<i>.svg`: coordinates relative to the
pocket's bounding-box centre with y negated (SolidCraft's `sketch.insert_svg` flips y back).
The foam sheet reuses `outline2foam.sheet`: the panel is the bin's outer footprint and the
pockets are the same polygons moved by the lip margin, so a foam block cut from the sheet
replaces the printed bin in the same drawer cell. `outline2foam.sheet` writes the DXF, the
printable SVG (with the check strip) and the manifest.
"""

from __future__ import annotations

import json
import xml.etree.ElementTree as ET
from pathlib import Path

from outline2foam.sheet import Pocket, Refusal, Sheet, write_dxf, write_svg

SHADOWFOAM_BASE_MM = 10.0  # the base the Shadow Foam guide says to leave under a pocket
BBOX_TOLERANCE_MM = 0.05  # the manifest bbox against the pocket SVG's own bounding box


class TrayError(Exception):
    """The directory is not an outline2tray output, or its files disagree (exit 2)."""


def read_pocket_svg(path: Path) -> tuple[list[tuple[float, float]], list[list[tuple[float, float]]]]:
    """The polygons of a pocket-<i>.svg: the first is the outer contour, the rest holes."""
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as exc:
        raise TrayError(f"cannot read {path}: {exc}") from exc
    if "<!DOCTYPE" in raw or "<!ENTITY" in raw:
        raise TrayError(f"{path}: DOCTYPE/ENTITY declarations are refused")
    try:
        root = ET.fromstring(raw)  # refused DOCTYPE/ENTITY above; our own generated format
    except ET.ParseError as exc:
        raise TrayError(f"{path}: not valid XML: {exc}") from exc
    rings: list[list[tuple[float, float]]] = []
    for child in root:
        if child.tag.split("}")[-1] != "polygon":
            raise TrayError(f"{path}: unexpected element <{child.tag}> (only <polygon> is written)")
        pts: list[tuple[float, float]] = []
        for token in (child.get("points") or "").split():
            a, b = token.split(",")
            pts.append((float(a), float(b)))
        if len(pts) < 3:
            raise TrayError(f"{path}: a polygon needs at least 3 points, got {len(pts)}")
        rings.append(pts)
    if not rings:
        raise TrayError(f"{path}: no <polygon> found")
    return rings[0], rings[1:]


def _bbox_centre(bbox: list[float], margin: float) -> tuple[float, float]:
    return (bbox[0] + bbox[2]) / 2 + margin, (bbox[1] + bbox[3]) / 2 + margin


def sheet_from_tray(tray_dir: Path, *, foam: float) -> tuple[Sheet, dict]:
    """The foam sheet for a tray directory, and the extra manifest fields (cut depth, base)."""
    manifest_path = tray_dir / "manifest.json"
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except OSError as exc:
        raise TrayError(f"cannot read {manifest_path}: {exc} (is {tray_dir} an outline2tray output?)") from exc
    except json.JSONDecodeError as exc:
        raise TrayError(f"{manifest_path}: not JSON: {exc}") from exc
    try:
        bin_spec = manifest["bin"]
        params = manifest["params"]
        outer_w, outer_d = (float(v) for v in bin_spec["outer_mm"])
        margin = float(params.get("margin_mm", 0.0))
        depth = float(params["tool_depth_mm"])
        clearance = float(params.get("clearance_mm", 0.0))
        web = float(params.get("web_mm", 0.0))
        entries = list(manifest["pockets"])
    except (KeyError, TypeError, ValueError) as exc:
        raise TrayError(f"{manifest_path}: not an outline2tray manifest (missing or bad {exc})") from exc
    if not entries:
        raise TrayError(f"{manifest_path}: no pockets")
    if not foam > 0:
        raise TrayError(f"--foam must be positive, got {foam:g} mm")
    if foam <= depth:
        raise Refusal(
            f"foam {foam:g} mm cannot hold a {depth:g} mm deep pocket and leave a base; "
            f"use --foam above {depth:g} mm"
        )

    pockets: list[Pocket] = []
    for i, entry in enumerate(entries):
        try:
            name = str(entry["svg"])
            bbox = [float(v) for v in entry["bbox_mm"]]
            area = float(entry["area_mm2"])
            source = str(entry.get("source", name))
            rotation = int(entry.get("rotation_deg", 0))
        except (KeyError, TypeError, ValueError) as exc:
            raise TrayError(f"{manifest_path}: pocket {i} is missing or has a bad {exc}") from exc
        if len(bbox) != 4:
            raise TrayError(f"{manifest_path}: pocket {i} bbox_mm needs 4 numbers, got {bbox}")
        outer, holes = read_pocket_svg(tray_dir / name)
        cx, cy = _bbox_centre(bbox, margin)

        def to_panel(points: list[tuple[float, float]]) -> list[tuple[float, float]]:
            # pocket_svg wrote (x - cx, -(y - cy)) in interior coordinates; shift by the margin
            return [(cx + x, cy - y) for x, y in points]

        points = to_panel(outer)
        xs = [p[0] for p in points]
        ys = [p[1] for p in points]
        x0, y0, x1, y1 = min(xs), min(ys), max(xs), max(ys)
        if (
            abs(x0 - (bbox[0] + margin)) > BBOX_TOLERANCE_MM
            or abs(y0 - (bbox[1] + margin)) > BBOX_TOLERANCE_MM
            or abs(x1 - (bbox[2] + margin)) > BBOX_TOLERANCE_MM
            or abs(y1 - (bbox[3] + margin)) > BBOX_TOLERANCE_MM
        ):
            raise TrayError(f"{manifest_path}: pocket {i} bbox_mm does not match {name}")
        pockets.append(
            Pocket(
                source=source,
                rotation=rotation,
                x=x0,
                y=y0,
                width=x1 - x0,
                height=y1 - y0,
                area=area,
                points=points,
                holes=[to_panel(h) for h in holes],
            )
        )

    sheet = Sheet(
        drawer_w=outer_w,
        drawer_h=outer_d,
        foam=foam,
        clearance=clearance,
        web=web,
        pockets=pockets,
    )
    meta = {
        "tray": {
            "cells": list(bin_spec.get("cells", [])),
            "height_units": bin_spec.get("height_units"),
            "outer_mm": [outer_w, outer_d],
            "margin_mm": margin,
        },
        "cut": {
            "tool_depth_mm": depth,
            "foam_mm": foam,
            "base_mm": round(foam - depth, 4),
        },
    }
    return sheet, meta


def write_foam_sheet(sheet: Sheet, meta: dict, out_dir: Path) -> dict[str, Path]:
    """Write sheet.dxf, sheet.svg and manifest.json (the outline2foam sheet format)."""
    out_dir.mkdir(parents=True, exist_ok=True)
    manifest = sheet.manifest()
    manifest.update(meta)
    manifest["source"] = "tray2foam"
    paths = {
        "manifest": out_dir / "manifest.json",
        "dxf": out_dir / "sheet.dxf",
        "svg": out_dir / "sheet.svg",
    }
    paths["manifest"].write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    write_dxf(sheet, paths["dxf"])
    write_svg(sheet, paths["svg"])
    return paths
