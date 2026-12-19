{ config, ... }:
{
  treefmt = {
    projectRootFile = "flake.nix";

    programs.nixfmt.enable = true;

    settings.global.excludes = [
      "flake.lock"
      "docs/research/**"
    ];
  };

  formatter = config.treefmt.build.wrapper;
}
