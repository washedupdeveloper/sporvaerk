"""Pocket geometry and deterministic shelf placement for a foam cut sheet."""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path

from shapely.geometry import Polygon

from .outline import Outline

EPS = 1e-6

# The printed sheet carries a check strip below the drawer panel: two rulers and an
# instruction. It lives only on sheet.svg (the page you print); sheet.dxf is the cut file.
CHECK_STRIP_MM = 22.0
RULER_X0 = 5.0
CHECK_INSTRUCTION = "PRINT AT 100% (no fit-to-page). Measure both bars: 100 mm and 3 in (76.2 mm)."


@dataclass(frozen=True)
class Ruler:
    """A calibration bar: overall length in mm, tick spacings in mm, page y (y-up)."""

    name: str
    length_mm: float
    minor_mm: float
    major_mm: float
    y_mm: float
    line_id: str


RULERS = (
    Ruler("100 mm", 100.0, 1.0, 10.0, 12.6, "ruler-100mm"),
    Ruler("3 in", 76.2, 6.35, 25.4, 4.4, "ruler-3in"),
)


class Refusal(Exception):
    """A tool cannot be placed on the sheet; the message names the tool and both sizes."""


@dataclass
class Pocket:
    source: str
    rotation: int  # 0 or 90
    x: float  # bottom-left of the placed bounding box, mm from the panel's bottom-left
    y: float
    width: float
    height: float
    area: float
    points: list[tuple[float, float]]  # exterior contour in panel coordinates
    holes: list[list[tuple[float, float]]] = field(default_factory=list)

    def bbox(self) -> tuple[float, float, float, float]:
        return self.x, self.y, self.x + self.width, self.y + self.height


@dataclass
class Sheet:
    drawer_w: float
    drawer_h: float
    foam: float
    clearance: float
    web: float
    pockets: list[Pocket]

    def manifest(self) -> dict:
        return {
            "drawer": {"width": self.drawer_w, "height": self.drawer_h},
            "foam_mm": self.foam,
            "clearance_mm": self.clearance,
            "web_mm": self.web,
            "panel": {"width": self.drawer_w, "height": self.drawer_h},
            "page": {
                "width": self.drawer_w,
                "height": self.drawer_h + CHECK_STRIP_MM,
                "panel_y": CHECK_STRIP_MM,
                "check_strip_mm": CHECK_STRIP_MM,
            },
            "rulers": [
                {
                    "name": r.name,
                    "length_mm": round(r.length_mm, 4),
                    "major_mm": round(r.major_mm, 4),
                    "x": RULER_X0,
                    "y": r.y_mm,
                }
                for r in RULERS
            ],
            "layers": ["panel", "pocket", "label"],
            "units": "mm",
            "pockets": [
                {
                    "source": p.source,
                    "index": i,
                    "rotation_deg": p.rotation,
                    "x": round(p.x, 4),
                    "y": round(p.y, 4),
                    "bbox": [round(v, 4) for v in p.bbox()],
                    "width": round(p.width, 4),
                    "height": round(p.height, 4),
                    "area_mm2": round(p.area, 4),
                    "hole_count": len(p.holes),
                    "points": [[round(x, 4), round(y, 4)] for x, y in p.points],
                }
                for i, p in enumerate(self.pockets)
            ],
        }


def _pocket_polygon(outline: Outline, clearance: float) -> Polygon:
    """The outline (with its interior rings) buffered outward by the fit clearance."""
    ring = outline.outer
    poly = Polygon(ring, holes=outline.holes or None)
    if not poly.is_valid:
        poly = poly.buffer(0)
    if poly.is_empty or poly.area <= 0:
        raise ValueError(f"{outline.source}: degenerate outline (zero area)")
    buffered = poly.buffer(clearance, join_style=1, mitre_limit=5.0, quad_segs=16)
    if buffered.geom_type == "MultiPolygon":
        buffered = max(buffered.geoms, key=lambda g: g.area)
    if not isinstance(buffered, Polygon):
        raise ValueError(f"{outline.source}: outline did not buffer to a single polygon")
    return buffered


def _rotated(pts: list[tuple[float, float]], rotation: int) -> list[tuple[float, float]]:
    if rotation == 0:
        return pts
    return [(-y, x) for x, y in pts]  # 90 degrees counter-clockwise


def _normalise_bbox(pts: list[tuple[float, float]]) -> tuple[list[tuple[float, float]], float, float]:
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    min_x, min_y = min(xs), min(ys)
    return [(x - min_x, y - min_y) for x, y in pts], max(xs) - min_x, max(ys) - min_y


def plan(
    drawer_w: float,
    drawer_h: float,
    foam: float,
    clearance: float,
    web: float,
    outlines: list[Outline],
) -> Sheet:
    """Place every outline on a shelf-packed sheet.

    Deterministic: outlines in input order, each in the first rotation (0, then 90) that fits
    the current row, opening a new row when neither does. The web is kept between pockets and
    from every pocket to the panel edge. Both dimensions are mm.
    """
    usable_w = drawer_w - 2 * web
    usable_h = drawer_h - 2 * web
    if usable_w <= 0 or usable_h <= 0:
        raise Refusal(f"drawer {drawer_w:g} x {drawer_h:g} mm leaves no room inside a {web:g} mm web")

    prepared: list[tuple[Outline, dict[int, tuple[list[tuple[float, float]], float, float, list[list[tuple[float, float]]], float]]]] = []
    for outline in outlines:
        geom = _pocket_polygon(outline, clearance)
        variants = {}
        for rotation in (0, 90):
            outer = [(float(x), float(y)) for x, y in geom.exterior.coords[:-1]]
            outer = _rotated(outer, rotation)
            outer, w, h = _normalise_bbox(outer)
            holes = []
            for ring in geom.interiors:
                ring_pts = _rotated([(float(x), float(y)) for x, y in ring.coords[:-1]], rotation)
                holes.append(ring_pts)
            # Normalise holes with the same offset as the exterior.
            if holes and rotation in (0, 90):
                xs = [p[0] for p in geom.exterior.coords[:-1]]
                ys = [p[1] for p in geom.exterior.coords[:-1]]
                if rotation == 0:
                    ox, oy = min(xs), min(ys)
                    holes = [[(x - ox, y - oy) for x, y in ring] for ring in holes]
                else:
                    rx = [(-y, x) for x, y in geom.exterior.coords[:-1]]
                    ox = min(p[0] for p in rx)
                    oy = min(p[1] for p in rx)
                    holes = [[(x - ox, y - oy) for x, y in ring] for ring in holes]
            variants[rotation] = (outer, w, h, holes, geom.area)
        prepared.append((outline, variants))

    pockets: list[Pocket] = []
    cursor_x, cursor_y, row_h = 0.0, 0.0, 0.0
    for outline, variants in prepared:
        placed = None
        # 1) current row, rotation 0 then 90; 2) new row, rotation 0 then 90.
        for new_row in (False, True):
            for rotation in (0, 90):
                outer, w, h, holes, area = variants[rotation]
                if w > usable_w + EPS or h > usable_h + EPS:
                    continue
                if new_row:
                    nx, ny = 0.0, cursor_y + (row_h + web if row_h else 0.0)
                else:
                    nx = cursor_x + (web if cursor_x else 0.0)
                    ny = cursor_y
                if nx + w <= usable_w + EPS and ny + h <= usable_h + EPS:
                    placed = (rotation, outer, w, h, holes, area, nx, ny)
                    break
            if placed:
                break
        if placed is None:
            # Rotate-only oversize is the common case: report the best raw size.
            clean_w = variants[0][1]
            clean_h = variants[0][2]
            if clean_w > usable_w + EPS and clean_h > usable_h + EPS:
                raise Refusal(
                    f"{outline.source}: tool {clean_w:.1f} x {clean_h:.1f} mm (with {clearance:g} mm "
                    f"clearance) is larger than drawer {drawer_w:g} x {drawer_h:g} mm"
                )
            raise Refusal(
                f"{outline.source}: tool {clean_w:.1f} x {clean_h:.1f} mm (with {clearance:g} mm "
                f"clearance) cannot be placed in drawer {drawer_w:g} x {drawer_h:g} mm with a "
                f"{web:g} mm web"
            )
        rotation, outer, w, h, holes, area, nx, ny = placed
        # Panel coordinates: web margin from the bottom-left + cursor offset.
        px, py = web + nx, web + ny
        pockets.append(
            Pocket(
                source=str(outline.source.name),
                rotation=rotation,
                x=px,
                y=py,
                width=w,
                height=h,
                area=area,
                points=[(x + px, y + py) for x, y in outer],
                holes=[[(x + px, y + py) for x, y in ring] for ring in holes],
            )
        )
        if ny == cursor_y:
            cursor_x, row_h = nx + w, max(row_h, h)
        else:
            cursor_x, cursor_y, row_h = nx + w, ny, h

    return Sheet(
        drawer_w=drawer_w,
        drawer_h=drawer_h,
        foam=foam,
        clearance=clearance,
        web=web,
        pockets=pockets,
    )


def check_separation(sheet: Sheet) -> None:
    """Assert every pocket lies inside the panel and every pair is at least web apart."""
    w = sheet.web
    for p in sheet.pockets:
        x0, y0, x1, y1 = p.bbox()
        if x0 < w - 1e-4 or y0 < w - 1e-4 or x1 > sheet.drawer_w - w + 1e-4 or y1 > sheet.drawer_h - w + 1e-4:
            raise AssertionError(f"{p.source}: pocket {(x0, y0, x1, y1)} violates the panel or web margin")
    for i, a in enumerate(sheet.pockets):
        ax0, ay0, ax1, ay1 = a.bbox()
        for b in sheet.pockets[i + 1 :]:
            bx0, by0, bx1, by1 = b.bbox()
            gap_x = max(bx0 - ax1, ax0 - bx1, 0.0)
            gap_y = max(by0 - ay1, ay0 - by1, 0.0)
            if max(gap_x, gap_y) < w - 1e-4:
                raise AssertionError(
                    f"{a.source} and {b.source}: gap {max(gap_x, gap_y):.3f} mm is closer than the {w:g} mm web"
                )


def write_dxf(sheet: Sheet, path: Path) -> None:
    import ezdxf

    doc = ezdxf.new("R2010")
    doc.header["$INSUNITS"] = 4  # millimetres
    doc.header["$MEASUREMENT"] = 1
    for name, color in (("panel", 7), ("pocket", 1), ("label", 3)):
        if name not in doc.layers:
            doc.layers.add(name, color=color)
    msp = doc.modelspace()
    msp.add_lwpolyline(
        [(0.0, 0.0), (sheet.drawer_w, 0.0), (sheet.drawer_w, sheet.drawer_h), (0.0, sheet.drawer_h)],
        close=True,
        dxfattribs={"layer": "panel"},
    )
    for p in sheet.pockets:
        msp.add_lwpolyline(p.points, close=True, dxfattribs={"layer": "pocket"})
        for ring in p.holes:
            msp.add_lwpolyline(ring, close=True, dxfattribs={"layer": "pocket"})
        label = f"{Path(p.source).stem} {p.rotation}deg" if p.rotation else Path(p.source).stem
        msp.add_text(
            label[:40],
            height=min(5.0, max(2.0, p.height / 4)),
            dxfattribs={"layer": "label"},
        ).set_placement((p.x + 1.0, p.y + p.height + 1.5 if p.y + p.height + 7 < sheet.drawer_h else p.y + p.height - 6))
    doc.saveas(path)


def write_svg(sheet: Sheet, path: Path) -> None:
    """Write the printable page: the panel on top, the check strip below it.

    Page coordinates are y-up millimetres with the panel's bottom-left at
    (0, CHECK_STRIP_MM); the SVG flips y about the page height. The panel occupies the top
    `drawer_h` mm and the strip the bottom CHECK_STRIP_MM, so a pocket drawn at panel (x, y)
    lands at page (x, y + CHECK_STRIP_MM).
    """
    w = sheet.drawer_w
    panel_h = sheet.drawer_h
    page_h = panel_h + CHECK_STRIP_MM

    def sy(y_page: float) -> float:
        return page_h - y_page

    def pts(points: list[tuple[float, float]]) -> str:
        return " ".join(f"{x:.4f},{sy(CHECK_STRIP_MM + y):.4f}" for x, y in points)

    def fmt(v: float) -> str:
        return f"{v:.4f}"

    lines = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:g}mm" height="{page_h:g}mm" viewBox="0 0 {w:g} {page_h:g}">',
        f'  <title>sporvaerk foam cut sheet {w:g} x {panel_h:g} mm, foam {sheet.foam:g} mm, print at 100%</title>',
        f'  <rect x="0" y="0" width="{w:g}" height="{panel_h:g}" fill="none" stroke="black" stroke-width="0.4"/>',
    ]
    for p in sheet.pockets:
        lines.append(
            f'  <polygon points="{pts(p.points)}" fill="none" stroke="black" stroke-width="0.4"/>'
        )
        for ring in p.holes:
            lines.append(
                f'  <polygon points="{pts(ring)}" fill="none" stroke="black" stroke-width="0.4"/>'
            )
        lines.append(
            f'  <text x="{p.x + 1:.4f}" y="{sy(CHECK_STRIP_MM + p.y + 1):.4f}" font-size="4" fill="black">{Path(p.source).stem}</text>'
        )

    # --- check strip: instruction + calibration rulers (page y 0..CHECK_STRIP_MM)
    lines.append('  <g id="check-strip">')
    lines.append(
        f'    <text x="{RULER_X0:g}" y="{fmt(sy(20.6))}" font-size="2.6" fill="black">{CHECK_INSTRUCTION}</text>'
    )
    for r in RULERS:
        x1 = RULER_X0
        x2 = RULER_X0 + r.length_mm
        y = r.y_mm
        lines.append(
            f'    <line id="{r.line_id}" x1="{fmt(x1)}" y1="{fmt(sy(y))}" x2="{fmt(x2)}" y2="{fmt(sy(y))}" '
            'stroke="black" stroke-width="0.3"/>'
        )
        n_major = int(round(r.length_mm / r.major_mm))
        n_minor = int(round(r.major_mm / r.minor_mm))
        for j in range(n_major + 1):
            xj = x1 + j * r.major_mm
            lines.append(
                f'    <line x1="{fmt(xj)}" y1="{fmt(sy(y))}" x2="{fmt(xj)}" y2="{fmt(sy(y + 3.6))}" '
                'stroke="black" stroke-width="0.3"/>'
            )
            label = f"{j * r.major_mm:g}" if r.major_mm != 25.4 else f"{j}"
            lines.append(
                f'    <text x="{fmt(xj)}" y="{fmt(sy(y - 2.0))}" font-size="2.4" text-anchor="middle" fill="black">{label}</text>'
            )
            if j == n_major:
                continue
            for k in range(1, n_minor):
                xk = xj + k * r.minor_mm
                if xk > x2 + 1e-6:
                    break
                lines.append(
                    f'    <line x1="{fmt(xk)}" y1="{fmt(sy(y))}" x2="{fmt(xk)}" y2="{fmt(sy(y + 1.8))}" '
                    'stroke="black" stroke-width="0.3"/>'
                )
        lines.append(
            f'    <text x="{fmt(x2 + 4)}" y="{fmt(sy(y - 0.8))}" font-size="2.6" fill="black">{r.name}</text>'
        )
    lines.append("  </g>")
    lines.append("</svg>")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_sheet(sheet: Sheet, out_dir: Path) -> dict[str, Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    manifest_path = out_dir / "manifest.json"
    dxf_path = out_dir / "sheet.dxf"
    svg_path = out_dir / "sheet.svg"
    manifest_path.write_text(json.dumps(sheet.manifest(), indent=2, sort_keys=True) + "\n", encoding="utf-8")
    write_dxf(sheet, dxf_path)
    write_svg(sheet, svg_path)
    return {"manifest": manifest_path, "dxf": dxf_path, "svg": svg_path}
