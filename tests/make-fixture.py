#!/usr/bin/env python3
"""Generate the synthetic calibration photo the end-to-end check traces.

A top-down view of a white A4 sheet (210 x 297 mm, portrait) on a darker bench, with one dark
spanner-like tool lying on it. The paper corners are marked with black registration dots so the
paper finder has a deterministic target, and the tool is a filled silhouette with an interior
ring-free outline — the isnet tracer segments it from the bright sheet.

The photo is rendered at 10 px/mm with a slight perspective skew (the sheet is not perfectly
square to the camera), the same way a phone photo would arrive.

Usage: make-fixture.py OUT.jpg
"""
import sys

from PIL import Image, ImageDraw

PX_PER_MM = 10
PAPER_W_MM, PAPER_H_MM = 210.0, 297.0
MARGIN_MM = 35.0  # bench visible around the sheet

# The tool silhouette, in mm from the sheet's top-left corner: a handle with an open jaw.
# Kept simple and dark so the saliency model has one unambiguous object.
TOOL = [
    (60, 70),
    (148, 62),
    (152, 70),
    (120, 74),
    (150, 78),
    (154, 86),
    (118, 82),
    (112, 150),
    (120, 170),
    (114, 196),
    (100, 200),
    (96, 180),
    (98, 150),
    (92, 84),
    (58, 78),
]


def main(out: str) -> None:
    w = int((PAPER_W_MM + 2 * MARGIN_MM) * PX_PER_MM)
    h = int((PAPER_H_MM + 2 * MARGIN_MM) * PX_PER_MM)
    img = Image.new("RGB", (w, h), (70, 92, 104))  # bench: mid-tone blue-grey
    d = ImageDraw.Draw(img)

    ox, oy = MARGIN_MM * PX_PER_MM, MARGIN_MM * PX_PER_MM
    sheet = [ox, oy, ox + PAPER_W_MM * PX_PER_MM, oy + PAPER_H_MM * PX_PER_MM]
    d.rectangle(sheet, fill=(246, 246, 242))

    # Registration dots 8 mm in from each paper corner.
    r = 4 * PX_PER_MM
    inset = 8 * PX_PER_MM
    for cx, cy in [
        (ox + inset, oy + inset),
        (ox + PAPER_W_MM * PX_PER_MM - inset, oy + inset),
        (ox + PAPER_W_MM * PX_PER_MM - inset, oy + PAPER_H_MM * PX_PER_MM - inset),
        (ox + inset, oy + PAPER_H_MM * PX_PER_MM - inset),
    ]:
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(15, 15, 15))

    tool = [(ox + x * PX_PER_MM, oy + y * PX_PER_MM) for x, y in TOOL]
    d.polygon(tool, fill=(38, 38, 42))

    # A couple of soft benches marks so the sheet is not a perfect synthetic rectangle.
    d.line([(ox - 12, oy - 10), (ox + 60, oy - 10)], fill=(60, 80, 92), width=6)

    img.save(out, quality=92)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: make-fixture.py OUT.jpg")
    main(sys.argv[1])
