"""Drawer layout: a Gridfinity bin band along the drawer's top edge and one foam panel below.

Coordinates are y-up millimetres with the drawer origin at its bottom-left corner. The grid
origin is the drawer corner; bins sit on 42 mm cells starting at grid column 0, row 0 = the
top row of the drawer (y from drawer_h - 42 to drawer_h). The foam panel is the full drawer
width below the bin band.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from outline2foam.sheet import Refusal, Sheet, check_separation
from outline2foam.sheet import plan as plan_foam

from .storage import ToolEntry

GRID_MM = 42.0
SCHEMA = "sporvaerk-layout/1"

# Tracefinity 0.12.0's own bin auto-sizing (backend/app/api/routes.py _build_bin_from_tools,
# stl_generator_manifold.py bin_interior_inset): the pocket reserve is wall/lip space on both
# sides (max(wall_thickness, LIP_D0 + LIP_D2 = 2.6 mm) with the stacking lip), plus 2 * cutout
# clearance, plus a 0.5 mm frame, snapped up to whole 42 mm units. Matching it exactly is what
# lets the planner say "this tool's Tracefinity bin is a 5x1" without a running server.
WALL_THICKNESS_MM = 1.6
LIP_INSET_MM = 2.6  # LIP_D0 1.9 + LIP_D2 0.7
AUTOSIZE_MARGIN_MM = 0.5
DEFAULT_HEIGHT_UNITS = 4
HEIGHT_UNIT_MM = 7.0
DEFAULT_CUTOUT_DEPTH_MM = 20.0
BIN_BASE_ALLOWANCE_MM = 10.0  # foam/floor left under a bin pocket (Shadow Foam's base)


class LayoutError(ValueError):
    """Bad layout input (unknown tool, bad dimensions)."""


@dataclass
class BinPlacement:
    tool: ToolEntry
    col: int
    row: int
    cols: int
    rows: int


def bin_cells(width: float, height: float, clearance: float, stacking_lip: bool = True, wall_thickness: float = WALL_THICKNESS_MM, padding: float = 0.0) -> tuple[int, int]:
    """Grid cells (cols, rows) Tracefinity's own auto-sizing gives a tool of this bounding box.

    cols = ceil((width + 2*clearance + 2*padding + 2*inset + 0.5) / 42), where inset is
    the wall/lip reserve (2.6 mm with the stacking lip, wall_thickness without) and
    padding is Tracefinity's nest_padding (material kept around the pockets).
    """
    inset = max(wall_thickness, LIP_INSET_MM if stacking_lip else 0.0)
    need_w = width + 2.0 * clearance + 2.0 * padding + 2.0 * inset + AUTOSIZE_MARGIN_MM
    need_h = height + 2.0 * clearance + 2.0 * padding + 2.0 * inset + AUTOSIZE_MARGIN_MM
    return max(1, math.ceil(need_w / GRID_MM - 1e-9)), max(1, math.ceil(need_h / GRID_MM - 1e-9))


def _orientation(tool: ToolEntry, clearance: float) -> tuple[int, int]:
    plain = bin_cells(tool.width, tool.height, clearance)
    swapped = bin_cells(tool.height, tool.width, clearance)
    # fewer rows first (keeps the foam panel tall), then fewer cells, then unrotated
    key_plain = (plain[1], plain[0] * plain[1], 0)
    key_swapped = (swapped[1], swapped[0] * swapped[1], 1)
    return plain if key_plain <= key_swapped else swapped


def resolve(tools: list[ToolEntry], token: str, flag: str) -> ToolEntry:
    matches = [t for t in tools if t.id == token or t.name.lower() == token.lower()]
    if not matches:
        names = ", ".join(t.name for t in tools)
        raise LayoutError(f"{flag}: unknown tool {token!r}; available: {names}")
    if len(matches) > 1:
        raise LayoutError(f"{flag}: {token!r} matches several tools ({', '.join(t.id for t in matches)}); use the tool id")
    return matches[0]


def build_layout(
    *,
    drawer: tuple[float, float, float],
    tools: list[ToolEntry],
    bin_tools: list[ToolEntry],
    foam_tools: list[ToolEntry],
    foam_mm: float,
    clearance: float,
    web: float,
    sheet_max: tuple[float, float] | None,
    bin_clearance: float = 1.0,
) -> tuple[dict, Sheet | None]:
    """Return (layout document, foam Sheet or None). Raises Refusal / LayoutError.

    `clearance` is the foam pocket fit allowance; `bin_clearance` is Tracefinity's bin
    cutout_clearance (default 1.0) used to size Gridfinity footprints.
    """
    drawer_w, drawer_h, drawer_depth = drawer
    if drawer_w <= 0 or drawer_h <= 0 or drawer_depth <= 0:
        raise LayoutError(f"--drawer must have positive width, height and depth, got {drawer_w:g}x{drawer_h:g}x{drawer_depth:g}")
    if not bin_tools and not foam_tools:
        raise LayoutError("no tools selected for bins or foam")
    if foam_mm <= 0:
        raise LayoutError(f"--foam must be positive, got {foam_mm:g}")
    if clearance < 0 or web < 0 or bin_clearance < 0:
        raise LayoutError("--clearance, --bin-clearance and --web must not be negative")

    grid_cols = int(math.floor(drawer_w / GRID_MM + 1e-9))
    grid_rows_avail = int(math.floor(drawer_h / GRID_MM + 1e-9))

    # --- Gridfinity bins: shelf-packed from the top-left of the drawer
    placed: list[BinPlacement] = []
    col = row = row_h = 0
    for tool in bin_tools:
        cols, rows = _orientation(tool, bin_clearance)
        if cols > grid_cols:
            raise Refusal(
                f"drawer {drawer_w:g}x{drawer_h:g} mm is too small for the assigned bins: "
                f"{tool.name} needs {cols} grid columns of {GRID_MM:g} mm, the drawer has {grid_cols}"
            )
        if col + cols > grid_cols:
            row += row_h
            col = 0
            row_h = 0
        if row + rows > grid_rows_avail:
            raise Refusal(
                f"drawer {drawer_w:g}x{drawer_h:g} mm is too small for the assigned bins: "
                f"{tool.name} would end at grid row {row + rows}, the drawer has {grid_rows_avail} rows of {GRID_MM:g} mm"
            )
        placed.append(BinPlacement(tool=tool, col=col, row=row, cols=cols, rows=rows))
        col += cols
        row_h = max(row_h, rows)
    bin_rows = (row + row_h) if placed else 0

    # --- the foam panel below the bin band
    foam_h = drawer_h - bin_rows * GRID_MM
    sheet: Sheet | None = None
    if foam_tools:
        if foam_h <= 0:
            raise Refusal(
                f"drawer {drawer_w:g}x{drawer_h:g} mm leaves no foam height under {bin_rows} bin row(s) "
                f"({bin_rows * GRID_MM:g} mm)"
            )
        if sheet_max is not None and (drawer_w > sheet_max[0] + 1e-9 or foam_h > sheet_max[1] + 1e-9):
            raise Refusal(
                f"foam panel {drawer_w:g} x {foam_h:g} mm exceeds --sheet-max "
                f"{sheet_max[0]:g} x {sheet_max[1]:g} mm"
            )
        if foam_mm > drawer_depth:
            raise Refusal(f"foam {foam_mm:g} mm is thicker than the drawer depth {drawer_depth:g} mm")
        sheet = plan_foam(drawer_w, foam_h, foam_mm, clearance, web, [t.outline for t in foam_tools])
        check_separation(sheet)

    doc_f: dict = {
        "schema": SCHEMA,
        "units": "mm",
        "drawer": {"width": round(drawer_w, 4), "height": round(drawer_h, 4), "depth": round(drawer_depth, 4)},
        "gridfinity": {
            "unit_mm": GRID_MM,
            "bin_clearance_mm": bin_clearance,
            "wall_thickness_mm": WALL_THICKNESS_MM,
            "stacking_lip": True,
        },
        "bin_zone": {"rows": bin_rows, "height_mm": round(bin_rows * GRID_MM, 4)} if placed else None,
        "bins": [
            {
                "tool_id": p.tool.id,
                "tool": p.tool.name,
                "col": p.col,
                "row": p.row,
                "cols": p.cols,
                "rows": p.rows,
                "x_mm": round(p.col * GRID_MM, 4),
                "y_mm": round(drawer_h - (p.row + p.rows) * GRID_MM, 4),
            }
            for p in placed
        ],
        "foam": None,
    }
    if sheet is not None:
        doc_f["foam"] = {
            "panel": {"x": 0.0, "y": 0.0, "width": round(drawer_w, 4), "height": round(foam_h, 4)},
            "foam_mm": foam_mm,
            "clearance_mm": clearance,
            "web_mm": web,
            "tool_ids": [t.id for t in foam_tools],
            "tool_names": [t.name for t in foam_tools],
            "pocket_count": len(sheet.pockets),
            "pockets": [
                {
                    "source": p.source,
                    "rotation_deg": p.rotation,
                    "x": round(p.x, 4),
                    "y": round(p.y, 4),
                    "width": round(p.width, 4),
                    "height": round(p.height, 4),
                    "bbox": [round(v, 4) for v in p.bbox()],
                }
                for p in sheet.pockets
            ],
        }
    return doc_f, sheet


def validate(doc: object) -> list[str]:
    """Check a layout document against the schema documented in docs/usage-layout.md."""
    errors: list[str] = []
    if not isinstance(doc, dict):
        return ["layout must be a JSON object"]

    def num(v: object) -> bool:
        return isinstance(v, (int, float)) and not isinstance(v, bool)

    if doc.get("schema") != SCHEMA:
        errors.append(f"schema: expected {SCHEMA!r}, got {doc.get('schema')!r}")
    if doc.get("units") != "mm":
        errors.append(f"units: expected 'mm', got {doc.get('units')!r}")

    drawer = doc.get("drawer")
    dims: tuple[float, float, float] | None = None
    if not isinstance(drawer, dict) or not all(num(drawer.get(k)) and drawer.get(k) > 0 for k in ("width", "height", "depth")):
        errors.append("drawer: needs positive numeric width, height and depth")
    else:
        dims = (float(drawer["width"]), float(drawer["height"]), float(drawer["depth"]))

    grid = doc.get("gridfinity")
    if not isinstance(grid, dict) or grid.get("unit_mm") != GRID_MM:
        errors.append(f"gridfinity: needs unit_mm {GRID_MM:g}")
    else:
        if "bin_clearance_mm" in grid and not (num(grid["bin_clearance_mm"]) and grid["bin_clearance_mm"] >= 0):
            errors.append("gridfinity.bin_clearance_mm: expected a non-negative number")
        if "wall_thickness_mm" in grid and not (num(grid["wall_thickness_mm"]) and grid["wall_thickness_mm"] > 0):
            errors.append("gridfinity.wall_thickness_mm: expected a positive number")
        if "stacking_lip" in grid and not isinstance(grid["stacking_lip"], bool):
            errors.append("gridfinity.stacking_lip: expected a boolean")

    bins = doc.get("bins")
    if not isinstance(bins, list):
        errors.append("bins: expected a list")
        bins = []
    for i, b in enumerate(bins):
        if not isinstance(b, dict):
            errors.append(f"bins[{i}]: expected an object")
            continue
        for key in ("tool_id", "tool"):
            if not isinstance(b.get(key), str) or not b.get(key):
                errors.append(f"bins[{i}].{key}: expected a non-empty string")
        for key in ("col", "row", "cols", "rows"):
            if not isinstance(b.get(key), int) or isinstance(b.get(key), bool) or b.get(key) < (0 if key in ("col", "row") else 1):
                errors.append(f"bins[{i}].{key}: expected an integer ({'>= 0' if key in ('col', 'row') else '>= 1'})")
        for key in ("x_mm", "y_mm"):
            if not num(b.get(key)):
                errors.append(f"bins[{i}].{key}: expected a number")
        if dims is not None and all(isinstance(b.get(k), int) for k in ("col", "row", "cols", "rows")):
            if b["col"] + b["cols"] > dims[0] / GRID_MM + 1e-9:
                errors.append(f"bins[{i}]: column range {b['col']}+{b['cols']} exceeds the drawer width")
            if b["row"] + b["rows"] > dims[1] / GRID_MM + 1e-9:
                errors.append(f"bins[{i}]: row range {b['row']}+{b['rows']} exceeds the drawer height")

    zone = doc.get("bin_zone")
    if zone is not None:
        if not isinstance(zone, dict) or not isinstance(zone.get("rows"), int) or not num(zone.get("height_mm")):
            errors.append("bin_zone: expected {rows, height_mm} or null")
        elif abs(zone["height_mm"] - zone["rows"] * GRID_MM) > 1e-6:
            errors.append("bin_zone.height_mm: must equal rows * 42")
    if not bins and zone is not None:
        errors.append("bin_zone: must be null when bins is empty")

    foam = doc.get("foam")
    if foam is not None:
        if not isinstance(foam, dict):
            errors.append("foam: expected an object or null")
        else:
            panel = foam.get("panel")
            if not isinstance(panel, dict) or not all(num(panel.get(k)) for k in ("x", "y", "width", "height")):
                errors.append("foam.panel: needs numeric x, y, width, height")
            elif dims is not None:
                if panel["x"] < 0 or panel["y"] < 0 or panel["x"] + panel["width"] > dims[0] + 1e-6 or panel["y"] + panel["height"] > dims[1] + 1e-6:
                    errors.append("foam.panel: lies outside the drawer")
            for key in ("foam_mm", "clearance_mm", "web_mm"):
                if not num(foam.get(key)) or foam.get(key) < 0:
                    errors.append(f"foam.{key}: expected a non-negative number")
            for key in ("tool_ids", "tool_names"):
                if not isinstance(foam.get(key), list) or not all(isinstance(v, str) for v in foam.get(key)):
                    errors.append(f"foam.{key}: expected a list of strings")
            pockets = foam.get("pockets")
            if not isinstance(pockets, list):
                errors.append("foam.pockets: expected a list")
            else:
                if foam.get("pocket_count") != len(pockets):
                    errors.append(f"foam.pocket_count: {foam.get('pocket_count')!r} does not match {len(pockets)} pocket(s)")
                for i, p in enumerate(pockets):
                    if not isinstance(p, dict) or not isinstance(p.get("source"), str):
                        errors.append(f"foam.pockets[{i}]: expected an object with a source string")
                    else:
                        for key in ("x", "y", "width", "height"):
                            if not num(p.get(key)):
                                errors.append(f"foam.pockets[{i}].{key}: expected a number")
                        if dims is not None and num(p.get("width")) and num(p.get("height")):
                            pw = foam.get("panel", {}).get("width") if isinstance(foam.get("panel"), dict) else None
                            ph = foam.get("panel", {}).get("height") if isinstance(foam.get("panel"), dict) else None
                            if num(pw) and num(ph) and (p["x"] < 0 or p["y"] < 0 or p["x"] + p["width"] > pw + 1e-6 or p["y"] + p["height"] > ph + 1e-6):
                                errors.append(f"foam.pockets[{i}]: lies outside the foam panel")
            if isinstance(foam.get("tool_ids"), list) and isinstance(foam.get("pockets"), list):
                if foam["tool_ids"] and not foam["pockets"]:
                    errors.append("foam.pockets: empty although tools are assigned")
    if foam is None and bins and doc.get("bin_zone") is None:
        errors.append("bin_zone: must describe the placed bins")
    if not bins and foam is None:
        errors.append("layout: has neither bins nor foam")
    return errors
