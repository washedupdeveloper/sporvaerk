# Tasks — shared-tool-selection

- [x] 1.1 Add pure shared tool-selection and entry helpers in `ui/src/lib/binTools.ts` and unit tests covering requirements 1–5 in `ui/src/lib/binTools.test.ts` (`cd ui && pnpm test`).
- [x] 1.2 Replace the drawer's tool list and Board `+ <name>` / `New bin` controls in `ui/src/components/BinStep.svelte` with one checkbox + row **Tools** section, preserving bin identity and pending saves on active-tool switches and saving traced bins immediately (`cd ui && pnpm check`).
- [x] 1.3 Wire explicit `BinStart` handoff in `ui/src/App.svelte` (no Home `binStart` leak into trace handoff) and expose **New bin** in `ui/src/components/HomeStep.svelte` (`cd ui && pnpm build`).
- [x] 1.4 Reconcile `openspec/changes/workflow-redesign/specs/ui/spec.md` and update `docs/manual-testing.md`, `ui/README.md`, `ui/docs/design.md`, and `nix/ui.nix` (`nix flake check --keep-going`).

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI unit tests & types | `cd ui && pnpm test && pnpm check` | pending host verification (commands disabled in agent run) |
| OpenSpec & flake gate | `nix flake check --keep-going` | pending host verification (commands disabled in agent run) |
