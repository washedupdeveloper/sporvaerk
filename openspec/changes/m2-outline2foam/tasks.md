# Tasks — m2-outline2foam

- [ ] 1.1 Spec delta validated; fixtures: three closed outline SVGs (one spanning test) under `tests/fixtures/outlines/`.
  prove: `nix run .#openspec -- validate m2-outline2foam --strict`.
- [ ] 1.2 `outline2foam` CLI skeleton: parse `--drawer WxH`, `--foam`, `--clearance`, `--web`, `--out PREFIX`, positional SVGs; `--help`; exit codes; writes nothing before validating all inputs.
  prove: `nix run .#outline2foam -- --help` exits 0; `nix build .#checks.x86_64-linux.unit-outline2foam-cli`.
- [ ] 1.3 Geometry: shapely offset + validity check; placement with web; panel, pocket, label layers; DXF units mm; SVG at 1:1.
  prove: `nix develop -c pytest tests/test_outline2foam.py`.
- [ ] 1.4 Refusals: oversized tool, impossible web; stderr names the file.
  prove: `pytest tests/test_outline2foam.py -k refuse`.
- [ ] 1.5 Reproducibility: two runs, identical DXF entities.
  prove: `pytest tests/test_outline2foam.py -k reproducible`.
- [ ] 1.6 Package + app wired in the flake; docs page `docs/usage-outline2foam.md`; gate check `unit-outline2foam`; change archived.
  prove: `nix flake check --keep-going`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
