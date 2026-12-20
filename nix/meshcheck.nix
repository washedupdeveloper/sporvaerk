{
  pkgs,
  config,
  root,
  ...
}:
# `mesh-check` — measurements of an exported scan mesh (M7a): watertight?, bounding box in mm,
# triangle count; a scan directory also carries the scale record from meta.json.
let
  mesh-check = pkgs.writeShellApplication {
    name = "mesh-check";
    runtimeInputs = [ config.packages.sporvaerk-dev-python ];
    text = ''
      export PYTHONPATH="${config.packages.sporvaerk-py-src}''${PYTHONPATH:+:$PYTHONPATH}"
      exec python -m meshcheck "$@"
    '';
  };
in
{
  packages.mesh-check = mesh-check;

  apps.mesh-check = {
    type = "app";
    program = "${mesh-check}/bin/mesh-check";
    meta.description = "Measure an exported scan mesh: watertight?, bounding box in mm, triangle count";
  };

  checks.unit-meshcheck =
    pkgs.runCommand "unit-meshcheck"
      {
        nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
      }
      ''
        cp -r ${root}/src src
        cp -r ${root}/tests tests
        chmod -R u+w src tests
        export PYTHONPATH="$TMPDIR/src"
        pytest -q tests/test_meshcheck.py | tee $out
        test ''${PIPESTATUS[0]} -eq 0
      '';

  # The Windows batch is not executable here, so its contract is read from the file: the
  # headless pipeline tokens must be present, and the two flags measured to abort
  # RealityScan 2.2 with 0x80070057 before any command runs must not be.
  checks.unit-realityscan-cmd = pkgs.runCommand "unit-realityscan-cmd" { } ''
    f=${root}/scripts/realityscan-export.cmd
    for token in -headless -newScene -addFolder -align -selectMaximalComponent \
      -setReconstructionRegionAuto -calculateNormalModel -exportModel model.obj -save -quit \
      photos LOCALAPPDATA robocopy rmdir; do
      if ! grep -qF -- "$token" "$f"; then
        echo "realityscan-export.cmd lacks $token" >&2
        exit 1
      fi
    done
    for bad in -silent -stdConsole; do
      if grep -qF -- "$bad" "$f"; then
        echo "realityscan-export.cmd passes $bad (aborts RealityScan 2.2 with 0x80070057)" >&2
        exit 1
      fi
    done
    echo "PASS realityscan-export.cmd carries the headless pipeline and staging and avoids -silent/-stdConsole" > $out
  '';
}
