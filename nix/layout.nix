{
  pkgs,
  config,
  root,
  ...
}:
# `layout` — drawer layout planner: a Gridfinity bin band along the drawer's top edge and one
# foam panel below, from a Tracefinity tool library. Pure function of its arguments.
let
  layout = pkgs.writeShellApplication {
    name = "layout";
    runtimeInputs = [ config.packages.sporvaerk-dev-python ];
    text = ''
      export PYTHONPATH="${config.packages.sporvaerk-py-src}''${PYTHONPATH:+:$PYTHONPATH}"
      exec python -m layout "$@"
    '';
  };
in
{
  packages.layout = layout;

  apps.layout = {
    type = "app";
    program = "${layout}/bin/layout";
    meta.description = "Drawer layout planner: Gridfinity bins + foam panel from a Tracefinity tool library";
  };

  checks.unit-layout =
    pkgs.runCommand "unit-layout"
      {
        nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
      }
      ''
        cp -r ${root}/src src
        cp -r ${root}/tests tests
        chmod -R u+w src tests
        export PYTHONPATH="$TMPDIR/src"
        pytest -q tests/test_layout.py | tee $out
        test ''${PIPESTATUS[0]} -eq 0
      '';
}
