"""outline2tray — Tracefinity tool outlines into a SolidCraft tray (Gridfinity bin via plugin)."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from outline2foam.outline import OutlineError, load_tracefinity_svg

from .tray import (
    TrayError,
    build_manifest,
    build_script,
    choose_bin,
    pocket_svg,
)

PROG = "outline2tray"
VERSION = "0.1.0"
PLUGIN_ENV = "OUTLINE2TRAY_PLUGIN"


def parse_cells(text: str) -> tuple[int, int]:
    lowered = text.lower()
    for sep in ("x", "*"):
        if sep in lowered:
            a, b = lowered.split(sep, 1)
            w, d = int(a), int(b)
            if w < 1 or d < 1:
                raise argparse.ArgumentTypeError(f"cells must be at least 1x1, got {text!r}")
            return w, d
    raise argparse.ArgumentTypeError(f"expected WxD samples, got {text!r}")


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog=PROG,
        description=(
            "Cut traced tool outlines into a SolidCraft tray: a Gridfinity bin from the pinned "
            "Gridfinity plugin (solid, stacking lip) with one pocket per outline."
        ),
        epilog=(
            "Outputs in --out: bin.stl, bin.step, bin.sc (editable SolidCraft design), "
            "script.json (the SolidCraft command script) and manifest.json. "
            "Exit codes: 0 ok, 1 no bin fits or SolidCraft failed, 2 bad usage or input."
        ),
    )
    p.add_argument("--version", action="version", version=f"{PROG} {VERSION}")
    p.add_argument("--out", required=True, metavar="DIR", help="output directory for the bin and records")
    p.add_argument(
        "--tool-depth",
        required=True,
        type=float,
        metavar="MM",
        help="depth of the pocket cut into the bin top (the tool's height in the bin plus room)",
    )
    p.add_argument("--min-floor", type=float, default=3.0, metavar="MM", help="material kept below a pocket (default 3)")
    p.add_argument("--clearance", type=float, default=0.4, metavar="MM", help="fit clearance around an outline (default 0.4)")
    p.add_argument("--web", type=float, default=5.0, metavar="MM", help="gap between pockets and to the interior edge (default 5)")
    p.add_argument(
        "--margin",
        type=float,
        default=2.6,
        metavar="MM",
        help="inset from the bin's outer edge to the pocket area, clearing the stacking lip (default 2.6)",
    )
    p.add_argument("--cells", type=parse_cells, metavar="WxD", help="force the bin size in Gridfinity cells")
    p.add_argument(
        "--plugin",
        metavar="ZIP_OR_DIR",
        help=f"Gridfinity plugin zip or installed folder (default: ${PLUGIN_ENV})",
    )
    p.add_argument(
        "--plugins-dir",
        metavar="DIR",
        help="keep the installed plugin here instead of a temporary folder removed after the run",
    )
    p.add_argument("outlines", nargs="+", metavar="OUTLINE.svg", help="Tracefinity tool SVG outlines")
    return p


def _run(cmd: list[str], *, cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=900)


def _plugin_facts(cli: str, plugin: Path) -> dict:
    """Identity, version, approval hash and archive hash of the plugin.

    A directory is inspected with `plugin check --json` (no archive hash: it is never installed);
    a zip is dry-run through `plugin.install`, whose report carries the approval hash and the
    archive hash the real install requires.
    """
    if plugin.is_dir():
        r = _run([cli, "plugin", "check", "--json", str(plugin)])
    else:
        r = _run([cli, "exec", "plugin.install", json.dumps({"path": str(plugin), "dry_run": True})])
    if r.returncode != 0 or not r.stdout.strip():
        raise TrayError(f"{cli} could not read the plugin {plugin}: {(r.stderr or r.stdout).strip()[:600]}")
    try:
        facts = json.loads(r.stdout)
    except json.JSONDecodeError as exc:
        raise TrayError(f"{cli} plugin report for {plugin} is not JSON: {exc}") from exc
    for key in ("id", "approval"):
        if not facts.get(key):
            raise TrayError(f"plugin report for {plugin} has no {key!r}")
    if not plugin.is_dir() and not facts.get("archive"):
        raise TrayError(f"plugin report for {plugin} has no 'archive' hash")
    return facts


def _ensure_plugin(cli: str, facts: dict, plugin: Path, plugins_dir: Path) -> Path:
    """Install the plugin zip into plugins_dir (folder plugins are used where they are)."""
    installed = plugins_dir / facts["id"]
    if plugin.is_dir():
        return plugin
    if (installed / "plugin.json").is_file():
        return installed
    spec = {
        "path": str(plugin),
        "approval": facts["approval"],
        "archive": facts["archive"],
        "approve": {},
    }
    r = _run([cli, "--plugins-dir", str(plugins_dir), "--keep-plugin-approvals", "exec", "plugin.install", json.dumps(spec)])
    if r.returncode != 0 or not (installed / "plugin.json").is_file():
        raise TrayError(f"{cli} plugin.install failed for {plugin}: {(r.stderr or r.stdout).strip()[:600]}")
    return installed


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    out = Path(args.out).resolve()
    try:
        outlines = [load_tracefinity_svg(Path(p)) for p in args.outlines]
    except OutlineError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 2
    plugin_setting = args.plugin or os.environ.get(PLUGIN_ENV)
    if not plugin_setting:
        print(f"{PROG}: no Gridfinity plugin: pass --plugin or set {PLUGIN_ENV}", file=sys.stderr)
        return 2
    plugin = Path(plugin_setting)
    if not plugin.exists():
        print(f"{PROG}: plugin {plugin} does not exist", file=sys.stderr)
        return 2
    cli = shutil.which("solidcraft-cli")
    if not cli:
        print(f"{PROG}: solidcraft-cli is not on PATH", file=sys.stderr)
        return 2

    try:
        fit = choose_bin(
            outlines,
            clearance=args.clearance,
            web=args.web,
            margin=args.margin,
            tool_depth=args.tool_depth,
            min_floor=args.min_floor,
            cells=args.cells,
        )
        facts = _plugin_facts(cli, plugin)
    except TrayError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 1

    temp_plugins: Path | None = None
    try:
        if args.plugins_dir:
            plugins_dir = Path(args.plugins_dir).resolve()
            plugins_dir.mkdir(parents=True, exist_ok=True)
        else:
            temp_plugins = Path(tempfile.mkdtemp(prefix="outline2tray-plugins-"))
            plugins_dir = temp_plugins
        installed = _ensure_plugin(cli, facts, plugin, plugins_dir)

        out.mkdir(parents=True, exist_ok=True)
        pocket_files: list[str] = []
        for i, pocket in enumerate(fit.sheet.pockets):
            name = f"pocket-{i}.svg"
            (out / name).write_text(pocket_svg(pocket), encoding="utf-8")
            pocket_files.append(name)

        script = build_script(
            fit,
            plugin_path=str(installed),
            plugin_approval=facts["approval"],
            pocket_files=pocket_files,
            tool_depth=args.tool_depth,
        )
        (out / "script.json").write_text(json.dumps(script, indent=2) + "\n", encoding="utf-8")
        manifest = build_manifest(
            fit,
            plugin=facts,
            plugin_path=str(installed),
            pocket_files=pocket_files,
            tool_depth=args.tool_depth,
            clearance=args.clearance,
            web=args.web,
            margin=args.margin,
        )
        (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

        r = _run(
            [
                cli,
                "--plugins-dir",
                str(plugins_dir),
                "--keep-plugin-approvals",
                "run",
                "script.json",
                "--script-relative",
                "--out",
                "bin.stl",
                "--out",
                "bin.step",
                "--save",
                "bin.sc",
                "--quiet",
            ],
            cwd=out,
        )
        if r.returncode != 0:
            print(f"{PROG}: solidcraft-cli run failed:\n{(r.stderr or r.stdout).strip()[:2000]}", file=sys.stderr)
            return 1
        for name in ("bin.stl", "bin.step", "bin.sc"):
            if not (out / name).is_file():
                print(f"{PROG}: solidcraft-cli wrote no {name}", file=sys.stderr)
                return 1
    except TrayError as exc:
        print(f"{PROG}: {exc}", file=sys.stderr)
        return 1
    finally:
        if temp_plugins is not None:
            shutil.rmtree(temp_plugins, ignore_errors=True)

    w, d = fit.cells
    bw, bd = fit.outer_mm
    print(
        f"bin: {w} x {d} cells, {fit.units} height units ({bw:g} x {bd:g} x {fit.height_mm:g} mm plus the lip); "
        f"pockets: {len(fit.sheet.pockets)} at {args.tool_depth:g} mm deep"
    )
    print(f"outputs: {out}/bin.stl, bin.step, bin.sc, script.json, manifest.json")
    return 0


if __name__ == "__main__":
    sys.exit(main())
