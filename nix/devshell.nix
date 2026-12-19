{ pkgs, ... }:
{
  devShells.default = pkgs.mkShell {
    packages = with pkgs; [
      git
      jq
      openspec
      statix
      deadnix
    ];
    shellHook = ''
      # To stderr: `nix develop -c tool --json > out.json` must write JSON and nothing else.
      {
        echo "toolgrid devshell"
        echo "  nix fmt                format (nixfmt)"
        echo "  nix flake check        the gate"
        echo "  nix run .#openspec --  the spec CLI"
      } >&2
    '';
  };
}
