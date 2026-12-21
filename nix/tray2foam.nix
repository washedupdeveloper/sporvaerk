{
  pkgs,
  config,
  root,
  ...
}:
# `tray2foam` (M9) — rebuild an `outline2tray` bin as a 1:1 shadow-foam cut sheet: the bin's
# outer footprint as the panel, the bin's pockets at their tray positions, cut to the bin's
# pocket depth. Reuses `outline2foam`'s sheet writer (DXF layers, printable SVG with the check
# strip and rulers, manifest); pure function of its arguments, no CAD binary needed.
let
  tray2foam = pkgs.writeShellApplication {
    name = "tray2foam";
    runtimeInputs = [ config.packages.sporvaerk-dev-python ];
    text = ''
      export PYTHONPATH="${config.packages.sporvaerk-py-src}''${PYTHONPATH:+:$PYTHONPATH}"
      exec python -m tray2foam "$@"
    '';
  };
in
{
  packages.tray2foam = tray2foam;

  apps.tray2foam = {
    type = "app";
    program = "${tray2foam}/bin/tray2foam";
    meta.description = "Rebuild an outline2tray bin as a 1:1 shadow-foam cut sheet (DXF, SVG, manifest)";
  };

  checks.unit-tray2foam =
    pkgs.runCommand "unit-tray2foam"
      {
        nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
      }
      ''
        cp -r ${root}/src src
        cp -r ${root}/tests tests
        chmod -R u+w src tests
        export PYTHONPATH="$TMPDIR/src"
        pytest -q tests/test_tray2foam.py | tee $out
        test ''${PIPESTATUS[0]} -eq 0
      '';
}
