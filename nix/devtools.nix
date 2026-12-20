{ pkgs, ... }:
# The pinned Python environment local development and the M2 generator tests run in. It is a
# package, not an install: every module comes from the flake's nixpkgs pin, so the devshell,
# the checks and later apps resolve the same versions.
let
  python = pkgs.python313.withPackages (
    ps: with ps; [
      ezdxf
      networkx
      numpy
      pillow
      pytest
      shapely
      svgpathtools
      trimesh
    ]
  );
in
{
  packages.sporvaerk-dev-python = python;

  checks.dev-python-imports =
    pkgs.runCommand "dev-python-imports"
      {
        nativeBuildInputs = [ python ];
      }
      ''
        python - <<'PY' > $out
        import importlib.metadata as md
        import ezdxf, networkx, shapely, svgpathtools, trimesh  # noqa: F401
        for name in ["ezdxf", "networkx", "shapely", "svgpathtools", "trimesh", "numpy", "pillow", "pytest"]:
            print(f"{name} {md.version(name)}")
        print("PASS dev python imports the generator dependencies")
        PY
      '';
}
