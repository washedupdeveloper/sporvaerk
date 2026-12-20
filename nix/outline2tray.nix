{
  pkgs,
  config,
  root,
  ...
}:
# `outline2tray` (M8) — Tracefinity outline SVGs into a SolidCraft tray: a Gridfinity bin made by
# the pinned Gridfinity plugin (tharje/gridfinity-solidcraft), `inside` = Solid (for custom
# cutouts), with the traced outlines buffered by the fit clearance and cut into its top face.
# The generated command script drives the pinned solidcraft-cli; the plugin zip is a store path,
# so the app works offline (the plugin is installed into a temp plugins folder per run).
let
  pluginVersion = "1.7.6";
  gridfinity-plugin = pkgs.fetchurl {
    name = "gridfinity-${pluginVersion}.zip";
    url = "https://github.com/tharje/gridfinity-solidcraft/releases/download/v${pluginVersion}/gridfinity-${pluginVersion}.zip";
    hash = "sha256-20kqiYmoyNls+voKZr5HlTQeDgUw+qjZYKlui9wr88w=";
  };

  outline2tray = pkgs.writeShellApplication {
    name = "outline2tray";
    runtimeInputs = [
      config.packages.sporvaerk-dev-python
      config.packages.solidcraft-cli
    ];
    text = ''
      export PYTHONPATH="${config.packages.sporvaerk-py-src}''${PYTHONPATH:+:$PYTHONPATH}"
      export OUTLINE2TRAY_PLUGIN="${gridfinity-plugin}"
      exec python -m outline2tray "$@"
    '';
  };
in
{
  # The pinned plugin zip: exposed so a check or a run can install it explicitly.
  packages.gridfinity-plugin = gridfinity-plugin;

  packages.outline2tray = outline2tray;

  apps.outline2tray = {
    type = "app";
    program = "${outline2tray}/bin/outline2tray";
    meta.description = "Traced outlines into a SolidCraft Gridfinity bin with the pockets cut (STL, STEP, .sc)";
  };

  checks.unit-outline2tray =
    pkgs.runCommand "unit-outline2tray"
      {
        nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
      }
      ''
        cp -r ${root}/src src
        cp -r ${root}/tests tests
        chmod -R u+w src tests
        export PYTHONPATH="$TMPDIR/src"
        pytest -q tests/test_outline2tray.py | tee $out
        test ''${PIPESTATUS[0]} -eq 0
      '';

  checks.e2e-outline2tray =
    pkgs.runCommand "e2e-outline2tray"
      {
        nativeBuildInputs = [
          config.packages.sporvaerk-dev-python
          config.packages.solidcraft-cli
          outline2tray
        ];
        OUTLINE2TRAY_PLUGIN = "${gridfinity-plugin}";
      }
      ''
        cp -r ${root}/src src
        cp -r ${root}/tests tests
        chmod -R u+w src tests
        export PYTHONPATH="$TMPDIR/src"
        export HOME="$TMPDIR/home"
        mkdir -p "$HOME"
        export XDG_DATA_HOME="$TMPDIR/xdg-data"
        export XDG_CONFIG_HOME="$TMPDIR/xdg-config"
        export XDG_CACHE_HOME="$TMPDIR/xdg-cache"
        pytest -q tests/test_outline2tray_e2e.py | tee $out
        test ''${PIPESTATUS[0]} -eq 0
      '';
}
