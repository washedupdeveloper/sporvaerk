# Design — rename-to-sporvaerk

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| D1 | Rename globally, `toolgrid` -> `sporvaerk`, in every tracked text file, archived changes included. | Leaving the archive with the old name (a grep for the old name would still hit the record). | `git grep --cached -I -l -i toolgrid` leaves only `DECISIONS.md` and this record. |
| D2 | Rename the layout schema id to `sporvaerk-layout/1` rather than keeping `toolgrid-layout/1`. | Keeping the old schema string (the old name would linger in a public contract; no layout JSON exists to preserve). | `nix run .#layout -- --check` on a freshly written layout; `tests/test_layout.py` schema assertion. |
| D3 | Default data dir becomes `$XDG_DATA_HOME/sporvaerk`; no migration code. | Keeping the old default for continuity; a compatibility symlink. | `ls ~/.local/share/toolgrid ~/toolgrid-data` -> both absent, nothing to move. |
| D4 | GitHub repository `washedupdeveloper/sporvaerk`, public, `main` pushed over SSH. | Private repo (no reason: the flake is a public portfolio repo like phoenix). | `git ls-remote origin` shows `main`; API `GET /repos/washedupdeveloper/sporvaerk` -> 200. |
