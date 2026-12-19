"""outline2foam — turn traced tool outlines into a 1:1 drawer foam cut sheet."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from .outline import OutlineError, load_tracefinity_svg
from .sheet import Refusal, check_separation, plan, write_sheet

PROG = "outline2foam"
VERSION = "0.1.0"


def parse_dims(text: str) -> tuple[float, float]:
    for sep in ("x", "X", "*"):
        if sep in text:
            a, b = text.split(sep, 1)
            return float(a), float(b)
    raise argparse.ArgumentTypeError(f"expected WxH in mm, got {text!r}")


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog=PROG,
        description="Place traced tool outlines on a 1:1 foam cut sheet for a measured drawer.",
        epilog=(
            "Inputs are Tracefinity tool SVGs (GET /api/files/tools/<id>/tool.svg, mm units). "
            "Outputs: sheet.dxf, sheet.svg and manifest.json in the --out directory. "
            "Exit codes: 0 ok, 1 a tool cannot be placed, 2 bad usage or unreadable input."
        ),
    )
    p.add_argument("--version", action="version", version=f"{PROG} {VERSION}")
    p.add_argument("--drawer", required=True, metavar="WxH", type=parse_dims, help="drawer inside size in mm, e.g. 500x400")
    p.add_argument("--foam", metavar="MM", type=float, default=30.0, help="foam sheet thickness in mm (default 30)")
    p.add_argument("--clearance", metavar="MM", type=float, default=0.4, help="fit clearance added around each pocket (default 0.4)")
    p.add_argument("--web", metavar="MM", type=float, default=5.0, help="minimum web between pockets and to the edge (default 5)")
    p.add_argument("--out", required=True, metavar="DIR", help="output directory for sheet.dxf, sheet.svg, manifest.json")
    p.add_argument("outlines", nargs="+", metavar="OUTLINE.svg", help="one or more Tracefinity tool SVG outlines")
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    drawer_w, drawer_h = args.drawer
    if drawer_w <= 0 or drawer_h <= 0:
        print(f"{PROG}: --drawer must have positive dimensions, got {drawer_w:g}x{drawer_h:g}", file=sys.stderr)
        return 2
    if args.foam <= 0:
        print(f"{PROG}: --foam must be positive, got {args.foam:g}", file=sys.stderr)
        return 2
    if args.clearance < 0 or args.web < 0:
        print(f"{PROG}: --clearance and --web must not be negative", file=sys.stderr)
        return 2

    outlines = []
    for raw in args.outlines:
        path = Path(raw)
        try:
            outlines.append(load_tracefinity_svg(path))
        except OutlineError as exc:
            print(f"{PROG}: {exc}", file=sys.stderr)
            return 2
        except OSError as exc:
            print(f"{PROG}: cannot read {path}: {exc}", file=sys.stderr)
            return 2

    try:
        sheet = plan(drawer_w, drawer_h, args.foam, args.clearance, args.web, outlines)
    except Refusal as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 1
    except ValueError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 2

    try:
        check_separation(sheet)
    except AssertionError as exc:  # a planner bug, not user input
        print(f"{PROG}: internal placement error: {exc}", file=sys.stderr)
        return 3

    written = write_sheet(sheet, Path(args.out))
    print(
        f"{PROG}: {len(sheet.pockets)} pocket(s) on a {drawer_w:g} x {drawer_h:g} mm sheet "
        f"-> {written['dxf']}, {written['svg']}, {written['manifest']}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
