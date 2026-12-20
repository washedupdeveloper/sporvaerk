"""layout CLI: plan a drawer (Gridfinity bins + foam panel) from a Tracefinity tool library."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from outline2foam.sheet import Refusal, write_sheet

from .planner import LayoutError, build_layout, resolve, validate
from .storage import StorageError, load_tools

PROG = "layout"
VERSION = "0.1.0"


def parse_triple(text: str) -> tuple[float, float, float]:
    parts = text.lower().replace("*", "x").split("x")
    if len(parts) != 3:
        raise argparse.ArgumentTypeError(f"expected WxHxD in mm, got {text!r}")
    try:
        w, h, d = (float(p) for p in parts)
    except ValueError as exc:
        raise argparse.ArgumentTypeError(f"expected WxHxD in mm, got {text!r}") from exc
    return w, h, d


def parse_pair(text: str) -> tuple[float, float]:
    parts = text.lower().replace("*", "x").split("x")
    if len(parts) != 2:
        raise argparse.ArgumentTypeError(f"expected WxH in mm, got {text!r}")
    try:
        a, b = (float(p) for p in parts)
    except ValueError as exc:
        raise argparse.ArgumentTypeError(f"expected WxH in mm, got {text!r}") from exc
    return a, b


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog=PROG,
        description="Plan a drawer: Gridfinity bins along the top edge and one foam panel below, from a Tracefinity tool library.",
        epilog=(
            "Writes a layout JSON (schema sporvaerk-layout/1, documented in docs/usage-layout.md) "
            "and optionally the foam sheet (sheet.dxf, sheet.svg, manifest.json). "
            "Exit codes: 0 ok, 1 refused (drawer / sheet too small), 2 bad usage or input, 3 internal."
        ),
    )
    p.add_argument("--version", action="version", version=f"{PROG} {VERSION}")
    p.add_argument("--drawer", metavar="WxHxD", type=parse_triple, help="drawer inside width, height and depth in mm")
    p.add_argument("--tools", metavar="PATH", help="Tracefinity data dir, its storage/ dir, a user dir, or a tools.json file")
    p.add_argument("--select", action="append", metavar="NAME", help="tool name or id to lay out (repeatable; default: all tools)")
    p.add_argument("--bin", action="append", metavar="NAME", default=[], help="tool name or id for a Gridfinity bin (repeatable); the rest go to foam")
    p.add_argument("--sheet-max", metavar="WxH", type=parse_pair, help="largest foam sheet available; the foam panel must fit it")
    p.add_argument("--foam", metavar="MM", type=float, default=30.0, help="foam sheet thickness in mm (default 30)")
    p.add_argument("--clearance", metavar="MM", type=float, default=0.4, help="foam pocket fit clearance in mm (default 0.4)")
    p.add_argument("--bin-clearance", metavar="MM", type=float, default=1.0, help="bin cutout clearance Tracefinity uses to auto-size bins (default 1.0)")
    p.add_argument("--web", metavar="MM", type=float, default=5.0, help="minimum web between pockets and to the panel edge (default 5)")
    p.add_argument("--out", metavar="layout.json", help="write the layout JSON here")
    p.add_argument("--sheet-out", metavar="DIR", help="also write the foam sheet (sheet.dxf, sheet.svg, manifest.json) here")
    p.add_argument("--check", metavar="layout.json", help="validate an existing layout JSON and exit (0 valid, 2 invalid)")
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)

    if args.check:
        path = Path(args.check)
        try:
            doc = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            print(f"{PROG}: cannot read {path}: {exc}", file=sys.stderr)
            return 2
        errors = validate(doc)
        if errors:
            print(f"{PROG}: {path} is not a valid sporvaerk layout:", file=sys.stderr)
            for e in errors:
                print(f"  - {e}", file=sys.stderr)
            return 2
        foam = doc.get("foam") or {}
        print(f"{PROG}: valid layout: {len(doc.get('bins') or [])} bin(s), {foam.get('pocket_count', 0)} foam pocket(s)")
        return 0

    missing = [flag for flag, value in (("--drawer", args.drawer), ("--tools", args.tools), ("--out", args.out)) if value is None]
    if missing:
        print(f"{PROG}: missing {' '.join(missing)} (or use --check FILE)", file=sys.stderr)
        return 2

    try:
        tools = load_tools(Path(args.tools))
    except StorageError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 2

    try:
        selected = [resolve(tools, tok, "--select") for tok in args.select] if args.select else list(tools)
        # keep library order and drop duplicates
        seen: set[str] = set()
        selected = [t for t in selected if not (t.id in seen or seen.add(t.id))]
        bin_tools = [resolve(tools, tok, "--bin") for tok in args.bin]
        bin_ids = {t.id for t in bin_tools}
        missing_bins = [t.name for t in bin_tools if t.id not in {s.id for s in selected}]
        if missing_bins:
            raise LayoutError(f"--bin {missing_bins[0]!r} is not among the selected tools; add it with --select or drop --bin")
        foam_tools = [t for t in selected if t.id not in bin_ids]
        doc, sheet = build_layout(
            drawer=args.drawer,
            tools=tools,
            bin_tools=bin_tools,
            foam_tools=foam_tools,
            foam_mm=args.foam,
            clearance=args.clearance,
            web=args.web,
            sheet_max=args.sheet_max,
            bin_clearance=args.bin_clearance,
        )
    except Refusal as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 1
    except LayoutError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 2

    errors = validate(doc)
    if errors:  # a planner bug or schema drift, not user input
        print(f"{PROG}: internal layout error: {'; '.join(errors)}", file=sys.stderr)
        return 3

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")

    written = ""
    if args.sheet_out and sheet is not None:
        files = write_sheet(sheet, Path(args.sheet_out))
        written = f"; foam sheet -> {files['dxf']}, {files['svg']}, {files['manifest']}"

    foam = doc.get("foam") or {}
    print(
        f"{PROG}: {len(doc['bins'])} bin(s) [{(doc.get('bin_zone') or {}).get('rows', 0)} grid row(s)], "
        f"{foam.get('pocket_count', 0)} foam pocket(s) on a "
        f"{foam.get('panel', {}).get('width', 0):g} x {foam.get('panel', {}).get('height', 0):g} mm panel"
        f" -> {out}{written}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
