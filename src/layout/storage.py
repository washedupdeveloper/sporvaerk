"""Read the tool library written by Tracefinity (`<storage>/<user>/tools.json`)."""

from __future__ import annotations

import json
import re
from dataclasses import dataclass
from pathlib import Path

from outline2foam.outline import Outline


class StorageError(ValueError):
    """The path held no readable Tracefinity tool library."""


@dataclass
class ToolEntry:
    id: str
    name: str
    width: float
    height: float
    outline: Outline


def _slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-") or "tool"


def find_tools_json(path: Path) -> Path:
    """Locate tools.json from a Tracefinity data dir, its storage/ dir, a user dir, or a file."""
    path = Path(path)
    if path.is_file():
        if path.name != "tools.json":
            raise StorageError(f"{path}: expected a Tracefinity tools.json file")
        return path
    if not path.is_dir():
        raise StorageError(f"{path}: no such file or directory")

    def candidates(root: Path) -> list[Path]:
        return sorted(p / "tools.json" for p in root.iterdir() if p.is_dir() and (p / "tools.json").is_file())

    if (path / "tools.json").is_file():
        return path / "tools.json"
    found = candidates(path)
    if not found and (path / "storage").is_dir():
        # the launcher's --data-dir, which holds storage/<user>/tools.json
        found = candidates(path / "storage")
    if not found:
        raise StorageError(f"{path}: no tools.json found (expected storage/<user>/tools.json in a Tracefinity data dir)")
    if len(found) > 1:
        names = ", ".join(str(c.parent.name) for c in found)
        raise StorageError(f"{path}: several user libraries hold tools.json ({names}); pass the user directory you want")
    return found[0]


def load_tools(path: Path) -> list[ToolEntry]:
    """Parse tools.json into outline entries; tool points and rings are already in mm."""
    tools_json = find_tools_json(path)
    try:
        data = json.loads(tools_json.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise StorageError(f"{tools_json}: cannot read: {exc}") from exc
    if not isinstance(data, dict):
        raise StorageError(f"{tools_json}: expected an object keyed by tool id")

    entries: list[ToolEntry] = []
    stems: set[str] = set()
    for tid, raw in data.items():
        if not isinstance(raw, dict):
            raise StorageError(f"{tools_json}: tool {tid!r} is not an object")
        name = str(raw.get("name") or tid)
        pts = raw.get("points") or []
        if len(pts) < 3:
            raise StorageError(f"tool {tid} ({name}): needs at least 3 outline points, has {len(pts)}")
        try:
            outer = [(float(p["x"]), float(p["y"])) for p in pts]
        except (KeyError, TypeError, ValueError) as exc:
            raise StorageError(f"tool {tid} ({name}): malformed point: {exc}") from exc
        holes: list[list[tuple[float, float]]] = []
        for ring in raw.get("interior_rings") or []:
            if len(ring) < 3:
                continue
            try:
                holes.append([(float(p["x"]), float(p["y"])) for p in ring])
            except (KeyError, TypeError, ValueError) as exc:
                raise StorageError(f"tool {tid} ({name}): malformed interior ring: {exc}") from exc
        xs = [p[0] for p in outer]
        ys = [p[1] for p in outer]
        stem = _slug(name)
        if stem in stems:
            stem = f"{stem}-{_slug(tid)[:8]}"
        stems.add(stem)
        outline = Outline(source=Path(f"{stem}.svg"), outer=outer, holes=holes)
        entries.append(
            ToolEntry(
                id=str(raw.get("id") or tid),
                name=name,
                width=max(xs) - min(xs),
                height=max(ys) - min(ys),
                outline=outline,
            )
        )
    if not entries:
        raise StorageError(f"{tools_json}: the tool library is empty")
    return entries
