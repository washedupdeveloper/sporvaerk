{ pkgs, config, ... }:
{
  devShells.default = pkgs.mkShell {
    # Every tool is the flake's pin: `nix develop` is the environment for local work, `nix run`
    # for one command. Nothing is installed into a profile, and a tool a task needs is added
    # here (or in its own check's inputs) and proven by a check.
    packages = [
      config.packages.sporvaerk-dev-python
      config.packages.solidcraft-cli
      pkgs.coreutils
      pkgs.deadnix
      pkgs.git
      pkgs.jq
      pkgs.openscad-unstable
      pkgs.openspec
      pkgs.statix
    ];
    shellHook = ''
      # The generator package lives in src/: make `nix develop -c pytest tests/` find it.
      export PYTHONPATH="$PWD/src''${PYTHONPATH:+:$PYTHONPATH}"
      # To stderr: `nix develop -c tool --json > out.json` must write JSON and nothing else.
      {
        echo "sporvaerk devshell — python $(python --version 2>&1 | cut -d' ' -f2), openscad $(openscad --version 2>&1 | sed 's/OpenSCAD version //'), solidcraft-cli $(solidcraft-cli --version 2>&1 | cut -d' ' -f2)"
        echo "  nix develop -c pytest tests/   the generator and SolidCraft suites"
        echo "  nix fmt                        format (nixfmt)"
        echo "  nix flake check                the gate"
        echo "  nix run .#openspec --          the spec CLI"
      } >&2
    '';
  };
}
