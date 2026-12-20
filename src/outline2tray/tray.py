"""Pure logic for outline2tray: sizing, placement, pocket SVGs and the SolidCraft script.

No subprocesses here: the CLI in __main__.py drives `solidcraft-cli`, so the geometry and the
script shape are testable without the CAD binary. The outline parser and the shelf packer come
from the `outline2foam` package: the same Tracefinity SVG contract, clearance buffering and
web-separated placement the foam sheet uses.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from pathlib import Path

from outline2foam.outline import Outline
from outline2foam.sheet import Pocket, Refusal, Sheet, plan

GRID_CELL = 42.0  # Gridfinity cell, mm
GRID_GAP = 0.5  # the plugin's outer size is 42*n - 0.5 mm
HEIGHT_UNIT = 7.0  # Gridfinity height unit, mm
MAX_UNITS = 20  # the plugin's height range: 2..20 units
MAX_CELLS = 6  # the largest bin searched automatically, per side
# The plugin offsets the bin's solid by its `clearance` (0.25 mm default) from the position it
# is given: with placement "At the position" a bin at position (x, y) spans [x+0.25, x+0.25+w].
PLUGIN_CLEARANCE = 0.25
INSIDE_SOLID = "Solid (for custom cutouts)"
MIN_FLOOR = 0.0
POCKET_SVG_PAD = 1.0  # mm of viewBox padding around a pocket (insert_svg clips to the viewBox)


class TrayError(Exception):
    """No bin can hold the outlines, or a value is out of the plugin's range (exit 1)."""


@dataclass(frozen=True)
class Fit:
    """The chosen bin and the placed pockets inside it (panel coordinates, mm)."""

    cells: tuple[int, int]
    units: int
    sheet: Sheet

    @property
    def outer_mm(self) -> tuple[float, float]:
        return (GRID_CELL * self.cells[0] - GRID_GAP, GRID_CELL * self.cells[1] - GRID_GAP)

    @property
    def height_mm(self) -> float:
        return self.units * HEIGHT_UNIT


def height_units(tool_depth: float, min_floor: float) -> int:
    """Height units that hold the pocket depth plus the floor under it (plugin range 2..20)."""
    if tool_depth <= 0:
        raise TrayError(f"--tool-depth must be positive, got {tool_depth:g} mm")
    if min_floor < 0:
        raise TrayError(f"--min-floor must not be negative, got {min_floor:g} mm")
    units = max(2, math.ceil((tool_depth + min_floor) / HEIGHT_UNIT))
    if units > MAX_UNITS:
        raise TrayError(
            f"tool depth {tool_depth:g} mm + floor {min_floor:g} mm needs {units} height units, "
            f"more than the plugin's {MAX_UNITS}"
        )
    return units


def _candidates(cells: tuple[int, int] | None) -> list[tuple[int, int]]:
    if cells is not None:
        return [cells]
    return sorted(
        ((w, d) for w in range(1, MAX_CELLS + 1) for d in range(1, MAX_CELLS + 1)),
        key=lambda c: (c[0] * c[1], max(c), c[0]),
    )


def choose_bin(
    outlines: list[Outline],
    *,
    clearance: float,
    web: float,
    margin: float,
    tool_depth: float,
    min_floor: float,
    cells: tuple[int, int] | None = None,
    max_cells: int = MAX_CELLS,
) -> Fit:
    """The smallest bin (cells, by area) whose interior holds every buffered outline.

    The interior is the bin's outer size less `margin` on each side; `plan` then keeps the `web`
    from the interior's edge and between pockets, exactly as the foam sheet does.
    """
    if margin < 0:
        raise TrayError(f"--margin must not be negative, got {margin:g} mm")
    if clearance < 0 or web < 0:
        raise TrayError("--clearance and --web must not be negative")
    if not outlines:
        raise TrayError("at least one outline SVG is needed")
    units = height_units(tool_depth, min_floor)
    candidates = _candidates(cells)
    if cells is not None and max(cells) > max_cells:
        raise TrayError(f"bin {cells[0]}x{cells[1]} cells is larger than the {max_cells} cell search limit")

    last: str | None = None
    for w, d in candidates:
        iw = GRID_CELL * w - GRID_GAP - 2 * margin
        ih = GRID_CELL * d - GRID_GAP - 2 * margin
        if iw <= 0 or ih <= 0:
            last = f"bin {w}x{d} leaves no interior inside a {margin:g} mm margin"
            continue
        try:
            sheet = plan(iw, ih, 0.0, clearance, web, outlines)
        except Refusal as exc:
            last = str(exc)
            continue
        except ValueError as exc:
            raise TrayError(str(exc)) from exc
        return Fit(cells=(w, d), units=units, sheet=sheet)
    raise TrayError(
        "no bin up to "
        f"{max_cells}x{max_cells} cells holds the outlines ({last or 'no candidate fits'})"
    )


def pocket_svg(pocket: Pocket) -> str:
    """One placed pocket as an SVG in mm, centred on its bounding-box centre.

    Y is negated here: SVG y runs down, SolidCraft's `sketch.insert_svg` flips it back to a
    y-up sketch, so writing -y makes the imported loop equal the placed outline. The viewBox is
    padded by POCKET_SVG_PAD: `insert_svg` clips geometry to the viewBox (measured: a vertex
    5 mm outside lost 12.5 mm2), and a buffered outline's bbox touches the polygon. Holes are
    written as white polygons after the outer contour, as Tracefinity does.
    """
    cx = pocket.x + pocket.width / 2
    cy = pocket.y + pocket.height / 2
    w = pocket.width + 2 * POCKET_SVG_PAD
    h = pocket.height + 2 * POCKET_SVG_PAD

    def pts(points: list[tuple[float, float]]) -> str:
        return " ".join(f"{x - cx:.4f},{-(y - cy):.4f}" for x, y in points)

    lines = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.4f}mm" height="{h:.4f}mm" '
        f'viewBox="{-w / 2:.4f} {-h / 2:.4f} {w:.4f} {h:.4f}">',
        f'  <polygon points="{pts(pocket.points)}" fill="black" stroke="none"/>',
    ]
    for ring in pocket.holes:
        lines.append(f'  <polygon points="{pts(ring)}" fill="white" stroke="none"/>')
    lines.append("</svg>")
    return "\n".join(lines) + "\n"


def pocket_centre(fit: Fit, pocket: Pocket) -> tuple[float, float]:
    """The pocket's bbox centre in bin coordinates (the bin is centred on the origin)."""
    return (
        pocket.x + pocket.width / 2 - fit.sheet.drawer_w / 2,
        pocket.y + pocket.height / 2 - fit.sheet.drawer_h / 2,
    )


def plugin_params(fit: Fit) -> dict:
    """The `bin` entry parameters: a centred solid bin, no magnets, stacking lip on."""
    bw, bd = fit.outer_mm
    return {
        "width": fit.cells[0],
        "depth": fit.cells[1],
        "height": fit.units,
        "inside": INSIDE_SOLID,
        "stacking_lip": True,
        "holes_magnet": False,
        "placement": "At the position",
        "position_x": round(-bw / 2 - PLUGIN_CLEARANCE, 4),
        "position_y": round(-bd / 2 - PLUGIN_CLEARANCE, 4),
    }


def build_script(
    fit: Fit,
    *,
    plugin_path: str,
    plugin_approval: str,
    pocket_files: list[str],
    tool_depth: float,
) -> dict:
    """The SolidCraft command script: plugin bin, then one sketch of pocket SVGs cut to depth."""
    if len(pocket_files) != len(fit.sheet.pockets):
        raise TrayError("pocket_files does not match the placed pockets")
    commands: list[dict] = [
        {
            "command": "plugin.run",
            "params": {
                "path": plugin_path,
                "approval": plugin_approval,
                "entry": "bin",
                "params": plugin_params(fit),
            },
        }
    ]
    if fit.sheet.pockets:
        commands.append(
            {
                "command": "sketch.create",
                "params": {
                    "plane": "XY",
                    "name": "ToolPockets",
                    "offset": f"{fit.height_mm:g} mm",
                },
            }
        )
        for name, pocket in zip(pocket_files, fit.sheet.pockets):
            cx, cy = pocket_centre(fit, pocket)
            commands.append(
                {
                    "command": "sketch.insert_svg",
                    "params": {
                        "path": name,
                        "align": "center",
                        "at": [round(cx, 4), round(cy, 4)],
                    },
                }
            )
        commands.append({"command": "sketch.finish", "params": {}})
        commands.append(
            {
                "command": "solid.extrude",
                "params": {
                    "distance": f"{tool_depth:g} mm",
                    "direction": "negative",
                    "operation": "cut",
                    "name": "ToolPockets",
                },
            }
        )
    return {"commands": commands}


def build_manifest(
    fit: Fit,
    *,
    plugin: dict,
    plugin_path: str,
    pocket_files: list[str],
    tool_depth: float,
    clearance: float,
    web: float,
    margin: float,
) -> dict:
    """The record beside the exports: the bin, the plugin, the parameters and every pocket."""
    pockets = []
    for i, (pocket, name) in enumerate(zip(fit.sheet.pockets, pocket_files)):
        cx, cy = pocket_centre(fit, pocket)
        pockets.append(
            {
                "index": i,
                "source": Path(pocket.source).name,
                "svg": name,
                "rotation_deg": pocket.rotation,
                "center_mm": [round(cx, 4), round(cy, 4)],
                "bbox_mm": [round(v, 4) for v in pocket.bbox()],
                "width_mm": round(pocket.width, 4),
                "height_mm": round(pocket.height, 4),
                "area_mm2": round(pocket.area, 4),
                "hole_count": len(pocket.holes),
            }
        )
    return {
        "bin": {
            "cells": list(fit.cells),
            "height_units": fit.units,
            "outer_mm": [round(v, 4) for v in fit.outer_mm],
            "height_mm": round(fit.height_mm, 4),
            "inside": INSIDE_SOLID,
            "stacking_lip": True,
        },
        "interior_mm": {
            "width": round(fit.sheet.drawer_w, 4),
            "height": round(fit.sheet.drawer_h, 4),
        },
        "plugin": {
            "id": plugin.get("id"),
            "name": plugin.get("name"),
            "version": plugin.get("version"),
            "approval": plugin.get("approval"),
            "path": plugin_path,
        },
        "params": {
            "tool_depth_mm": tool_depth,
            "clearance_mm": clearance,
            "web_mm": web,
            "margin_mm": margin,
        },
        "pockets": pockets,
        "outputs": {"stl": "bin.stl", "step": "bin.step", "design": "bin.sc", "script": "script.json"},
    }
