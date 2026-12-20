{
  pkgs,
  config,
  root,
  ...
}:
# `outline2foam` — traced outline SVGs to a 1:1 foam cut sheet. Pure function of its arguments:
# no network, no state; the dependencies are the dev python env from the flake's pin.
let
  src = config.packages.sporvaerk-py-src;

  outline2foam = pkgs.writeShellApplication {
    name = "outline2foam";
    runtimeInputs = [ config.packages.sporvaerk-dev-python ];
    text = ''
      export PYTHONPATH="${src}''${PYTHONPATH:+:$PYTHONPATH}"
      exec python -m outline2foam "$@"
    '';
  };
in
{
  packages.outline2foam = outline2foam;

  apps.outline2foam = {
    type = "app";
    program = "${outline2foam}/bin/outline2foam";
    meta.description = "Outlines to a 1:1 drawer foam cut sheet (DXF, SVG, manifest)";
  };

  checks.unit-outline2foam =
    pkgs.runCommand "unit-outline2foam"
      {
        nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
      }
      ''
        cp -r ${root}/src src
        cp -r ${root}/tests tests
        chmod -R u+w src tests
        export PYTHONPATH="$TMPDIR/src"
        pytest -q tests/test_outline2foam.py | tee $out
        test ''${PIPESTATUS[0]} -eq 0
      '';
}
