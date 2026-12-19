# `nix run .#openspec` — the spec CLI, resolved through `flake.lock`.
#
# A tool the repository depends on is a flake output: `npx` and `npm install -g` resolve
# outside the lock at run time and leave a second version on PATH.
{ pkgs, ... }:
{
  packages.openspec = pkgs.openspec;

  apps.openspec = {
    type = "app";
    program = "${pkgs.openspec}/bin/openspec";
    # `nix flake show` reads meta.description from the app entry, not the package.
    meta.description = "OpenSpec CLI at the version pinned by flake.lock";
  };
}
