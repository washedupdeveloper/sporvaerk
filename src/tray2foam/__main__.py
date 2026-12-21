"""tray2foam — an outline2tray bin output directory into a 1:1 shadow-foam cut sheet."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from outline2foam.sheet import Refusal, check_separation

from .foam import SHADOWFOAM_BASE_MM, TrayError, sheet_from_tray, write_foam_sheet

PROG = "tray2foam"
VERSION = "0.1.0"


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog=PROG,
        description=(
            "Rebuild an outline2tray bin as a 1:1 shadow-foam cut sheet: the bin's outer "
            "footprint as the panel and the bin's pockets at their tray positions, cut to the "
            "bin's pocket depth in --foam MM thick foam."
        ),
        epilog=(
            "Input: the --out directory of outline2tray (manifest.json and pocket-<i>.svg). "
            "Outputs in --out: sheet.dxf (layers panel, pocket, label; 1:1 mm), sheet.svg "
            "(printable 1:1 with the 100 mm / 3 in check strip) and manifest.json. "
            "Exit codes: 0 ok, 1 the foam is too thin for the pockets, 2 bad usage or an "
            "unreadable tray directory."
        ),
    )
    p.add_argument("--version", action="version", version=f"{PROG} {VERSION}")
    p.add_argument(
        "--tray",
        required=True,
        metavar="DIR",
        help="an outline2tray output directory (manifest.json + pocket-<i>.svg)",
    )
    p.add_argument("--out", required=True, metavar="DIR", help="output directory for sheet.dxf, sheet.svg, manifest.json")
    p.add_argument(
        "--foam",
        type=float,
        default=30.0,
        metavar="MM",
        help="foam sheet thickness in mm (default 30); must exceed the bin's pocket depth",
    )
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    tray = Path(args.tray).resolve()
    out = Path(args.out).resolve()
    if tray == out:
        print(f"{PROG}: --out must be a different directory from --tray (both write manifest.json)", file=sys.stderr)
        return 2
    try:
        sheet, meta = sheet_from_tray(tray, foam=args.foam)
    except Refusal as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 1
    except TrayError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 2
    try:
        check_separation(sheet)
    except AssertionError as exc:  # a planner bug, not user input
        print(f"{PROG}: internal placement error: {exc}", file=sys.stderr)
        return 3
    written = write_foam_sheet(sheet, meta, out)
    cut = meta["cut"]
    print(
        f"{PROG}: {len(sheet.pockets)} pocket(s) on a {sheet.drawer_w:g} x {sheet.drawer_h:g} mm foam panel "
        f"(pocket depth {cut['tool_depth_mm']:g} mm, base {cut['base_mm']:g} mm in {cut['foam_mm']:g} mm foam) "
        f"-> {written['dxf']}, {written['svg']}, {written['manifest']}"
    )
    if cut["base_mm"] < SHADOWFOAM_BASE_MM:
        print(
            f"{PROG}: note: {cut['base_mm']:g} mm of foam left under the pocket is less than the "
            f"~{SHADOWFOAM_BASE_MM:g} mm Shadow Foam's guide keeps; a free-standing foam block is "
            f"safer with --foam {cut['tool_depth_mm'] + SHADOWFOAM_BASE_MM:g}",
            file=sys.stderr,
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
