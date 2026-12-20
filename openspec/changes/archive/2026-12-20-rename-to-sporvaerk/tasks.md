# Tasks — rename-to-sporvaerk

- [x] 1.1 Spec delta: `drawer-layout` schema id becomes `sporvaerk-layout/1`.
  prove: `nix run .#openspec -- validate rename-to-sporvaerk --strict`.
- [x] 1.2 Rename directory `~/projects/toolgrid` -> `~/projects/sporvaerk` and every tracked reference (launcher default data dir and banner included).
  prove: `git grep --cached -I -l -i toolgrid` leaves only `DECISIONS.md` and this change's own archive.
- [x] 1.3 `DECISIONS.md`: D1 struck through, dated row D13, O1 resolved; `MILESTONES.md` M7b names `washedupdeveloper/sporvaerk`.
  prove: grep of the rows in `DECISIONS.md` and `MILESTONES.md`.
- [x] 1.4 Change archived, gate green, GitHub repository created and `main` pushed.
  prove: `nix flake check --keep-going`; `git ls-remote origin`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Delta validates | `nix run .#openspec -- validate rename-to-sporvaerk --strict` | `Change 'rename-to-sporvaerk' is valid`; after archive `validate --all --strict` passes 6 specs |
| Old name only in the record | `git grep --cached -I -l -i toolgrid` | `DECISIONS.md`, `openspec/changes/archive/2026-12-20-rename-to-sporvaerk/{proposal,design,tasks}.md` |
| Layout tests | `nix develop -c pytest tests/test_layout.py -q` | `14 passed in 2.51s` |
| Gate | `nix flake check --keep-going` | `running 13 flake checks... all checks passed!` |
| Remote | `git ls-remote origin` | `5c28b7b8a04d6e8f126031bc9e229502af320fdf refs/heads/main` after the first push; API `GET /repos/washedupdeveloper/sporvaerk` -> 200, private false, default_branch main |
