# Design — m27-pinch-notch

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The pinch notch is **44 x 26 mm** (stadium): thumb breadth 50th/95th 20/24 mm + index pad 15/18 mm side by side = 35-42 mm, plus clearance; the notch long axis runs along the tool edge, the 26 mm across it. | 40 x 24 (single-finger hook — the pinch pads do not fit at 95th); 20 mm circle (tooltrace default; one finger); 36 x 20 (50th only). | `PINCH_NOTCH_LENGTH_MM`/`THICKNESS_MM` used by `addFingerNotch`; chip test expects width 44, height 26. |
| D2 | **Placement: straddling the middle of the long edge** — centre on the edge: top edge (y = minY, rotation 0) for a wide or square outline, left edge (x = minX, rotation 90) for a tall one. Half the thickness sits inside the outline, half outside (opening the pocket wall at pocket depth; a notch fully inside cuts nothing). | Centre of the bounding box (cuts nothing at pocket depth); a corner; an end (the foam example is a side-wall scoop, not an end-cap). | `ToolEditor.test.tsx` square outline → centre (10, 0); tall 20 x 40 → (0, 20) rotation 90. |
| D3 | The notch centre lies on the M26 symmetry axis (x = cx for wide, y = cy for tall), so `withCutout` snaps it onto the axis and keeps **one centred notch**; the M26 axis stays as live (across the middle), not the spine. | Spine axis (the default notch would be twinned onto the opposite edge); disabling symmetry for notches (the same pair would be a single odd notch off axis). | chip test `holes` length 1; M26 `withCutout` snapping. |
| D4 | The **drawn pill** keeps its 40 x 24 default and the Cutout menu label `40x24mm`; only the Finger notch chip changes. | Changing the dragged pill thickness (drawn pills are the free-form fallback; the chip is the measured pinch notch). | existing pill draw tests unchanged (height 24). |

## Notes — the shared channel (next stage, M28)

Not built here. A single channel through several aligned tools is a **bin-level cutout** (it
must survive removing any one tool), so it needs: a `channels` list on the bin model (backend
`BinModel` + API), cutters in `stl_generator_manifold` (stadium at cutout depth, in bin
coordinates), a bin-editor draw/select/delete flow, and the foam DXF generators. Held pending
the wrenches photo, which did not attach.
