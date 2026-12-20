"""outline2tray: Tracefinity tool outlines into a SolidCraft tray (M8).

A tray is a Gridfinity bin made by the pinned Gridfinity plugin (tharje/gridfinity-solidcraft,
`inside` = Solid (for custom cutouts)) with the traced outlines buffered by the fit clearance
and cut into the bin's top face as pockets.
"""

from .tray import (
    GRID_CELL,
    GRID_GAP,
    HEIGHT_UNIT,
    INSIDE_SOLID,
    PLUGIN_CLEARANCE,
    Fit,
    TrayError,
    build_script,
    build_manifest,
    choose_bin,
    height_units,
    pocket_svg,
)

__all__ = [
    "GRID_CELL",
    "GRID_GAP",
    "HEIGHT_UNIT",
    "INSIDE_SOLID",
    "PLUGIN_CLEARANCE",
    "Fit",
    "TrayError",
    "build_script",
    "build_manifest",
    "choose_bin",
    "height_units",
    "pocket_svg",
]
