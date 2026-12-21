# Tasks — m26-notch-symmetry

- [x] 1.1 `lib/symmetry.ts`: `centreAxis(points)` (bbox middle, perpendicular to the longer side) + `NOTCH_AXIS_MAGNET_MM = 3`.
- [x] 1.2 `ToolEditor.tsx`: `notchAxis()` (mirror axis if Mirror is on, else `centreAxis`), `snapToNotchAxis`, `withCutout(cutout, { noMirror })`; placement centred-or-paired; Shift single; drag keeps/creates/collapses the twin; resize, rotate, inspector edits and Delete act on the pair.
- [x] 1.3 tests: `symmetry.test.ts` centre-axis; `ToolEditor.test.tsx` pair, centred, Shift, draft pair; new move describe (twin follows, collapse, lone gains twin, delete both).
- [x] 1.4 `patches/tracefinity-notch-symmetry.patch` registered in `nix/tracefinity.nix`.
- [x] 1.5 docs: usage doc, DECISIONS row, MILESTONES M26, spec delta.
- [x] 1.6 Gate green, archived.
  prove: `nix flake check --keep-going` — `all checks passed!`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Frontend unit proof | `nix build .#checks.x86_64-linux.unit-tracefinity-frontend -L` | 21 files / 166 tests passed (new: `ToolEditor notch symmetry on move` 4 tests; off-centre pair, centred near-axis, Shift single, draft pair; `symmetry.test.ts` centre-axis case) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (16 flake checks incl. the e2e TypeScript pass); `openspec validate --all --strict` 10 passed |
| Live (phoenix) | `nix flake update sporvaerk` -> 7fca595, `sudo nixos-rebuild switch --flake .#workstation` (commit b497319) | service active; `/health` 200 |
| Live editor (browser, tool `bahco-4130`) | page render | editor svg present, toolbar `Select / Add point / Remove / Cutout / Finger notch / Mirror / …`; the tool's 1 saved notch untouched by the verification |
