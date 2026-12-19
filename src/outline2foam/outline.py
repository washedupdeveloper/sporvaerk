"""Parsing Tracefinity tool SVGs into polygons for the generators.

Tracefinity's `GET /api/files/tools/<id>/tool.svg` (routes.py, download_tool_svg) writes:

    <svg width="Wmm" height="Hmm" viewBox="min_x min_y W H">
      <polygon points="x,y x,y ..." fill="black" stroke="none"/>   (outer contour, mm)
      <polygon points="..." fill="white" stroke="none"/>            (interior rings, from
                                                                     finger holes / hollows)
    </svg>

One unit is one millimetre; the first polygon in document order is the outer contour in
millimetres centred on the origin. We parse that shape directly instead of svgpathtools'
generic path handling, so the unit contract is explicit and a transformed or unexpected
element is refused rather than silently mis-scaled.
"""

from __future__ import annotations

import re
import xml.etree.ElementTree as ET
from dataclasses import dataclass, field
from pathlib import Path

Number = tuple[float, float]

_SVG_NS = "{http://www.w3.org/2000/svg}"


@dataclass
class Outline:
    """One tool outline in millimetres, origin-centred, plus its interior rings."""

    source: Path
    outer: list[Number]
    holes: list[list[Number]] = field(default_factory=list)

    def bbox(self) -> tuple[float, float, float, float]:
        xs = [p[0] for p in self.outer]
        ys = [p[1] for p in self.outer]
        return min(xs), min(ys), max(xs), max(ys)

    def width(self) -> float:
        x0, _, x1, _ = self.bbox()
        return x1 - x0

    def height(self) -> float:
        _, y0, _, y1 = self.bbox()
        return y1 - y0


class OutlineError(ValueError):
    """The SVG is not a Tracefinity tool outline in millimetres."""


def _parse_points(text: str, source: Path) -> list[Number]:
    pts: list[Number] = []
    for token in text.split():
        parts = token.split(",")
        if len(parts) != 2:
            raise OutlineError(f"{source}: point {token!r} is not 'x,y'")
        try:
            pts.append((float(parts[0]), float(parts[1])))
        except ValueError as exc:
            raise OutlineError(f"{source}: point {token!r} is not numeric") from exc
    if len(pts) < 3:
        raise OutlineError(f"{source}: a polygon needs at least 3 points, got {len(pts)}")
    return pts


def _check_units(root: ET.Element, source: Path) -> None:
    width = root.get("width", "")
    height = root.get("height", "")
    view_box = root.get("viewBox", "")
    if not width.endswith("mm") or not height.endswith("mm"):
        raise OutlineError(
            f"{source}: expected width/height in mm (Tracefinity's SVG export), got "
            f"width={width!r} height={height!r}"
        )
    if len(view_box.split()) != 4:
        raise OutlineError(f"{source}: expected a 4-number viewBox, got {view_box!r}")
    if root.get("transform") or any(child.get("transform") for child in root):
        raise OutlineError(f"{source}: transformed elements are not supported (offline, mm-only)")


def load_tracefinity_svg(path: Path) -> Outline:
    """Parse a Tracefinity exported tool SVG. Raises OutlineError on anything else."""
    # The input is a file the user picked from their tool library, possibly exported from
    # someone else's. Refuse DTD/ENTITY declarations before the stdlib parser sees them:
    # no legitimate Tracefinity SVG has one, and they are the vector for XXE / entity expansion.
    raw = Path(path).read_text(encoding="utf-8", errors="strict")
    if "<!DOCTYPE" in raw or "<!ENTITY" in raw:
        raise OutlineError(f"{path}: DOCTYPE/ENTITY declarations are refused")
    try:
        root = ET.fromstring(raw)  # only reached without a DOCTYPE or ENTITY declaration
    except ET.ParseError as exc:
        raise OutlineError(f"{path}: not valid XML: {exc}") from exc
    if root.tag not in ("svg", _SVG_NS + "svg"):
        raise OutlineError(f"{path}: root element is {root.tag!r}, not <svg>")
    _check_units(root, path)

    polygons: list[list[Number]] = []
    for child in root:
        tag = child.tag.split("}")[-1]
        if tag != "polygon":
            raise OutlineError(f"{path}: unsupported element <{tag}>; only <polygon> is exported")
        points = _parse_points(child.get("points", ""), path)
        polygons.append(points)
    if not polygons:
        raise OutlineError(f"{path}: no <polygon> found; not a Tracefinity tool SVG")

    return Outline(source=path, outer=polygons[0], holes=polygons[1:])


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-") or "tool"
