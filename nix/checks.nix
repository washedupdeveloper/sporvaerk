{ root, pkgs, ... }:
let
  # A writable copy of the tracked tree. `root` is lexical `./.` in flake.nix, so it is the
  # flake's own source; interpolating it is a plain store-path reference.
  src = pkgs.runCommandLocal "sporvaerk-src" { } ''
    mkdir -p $out
    cp -r ${root}/. $out/
    chmod -R u+w $out
  '';
  ps = pkgs.python313Packages;
in
{
  checks = {
    openspec =
      pkgs.runCommand "openspec-validate"
        {
          nativeBuildInputs = [ pkgs.openspec ];
          # The sandbox has no network: telemetry would block until its connect timeout instead of
          # failing fast, so it is switched off here and not left to a user-level config file.
          OPENSPEC_TELEMETRY = "0";
          DO_NOT_TRACK = "1";
          CI = "1";
          HOME = "/build-home";
        }
        ''
          cp -r ${src} work
          chmod -R u+w work
          cd work
          openspec validate --all --strict
          touch $out
        '';

    # The pin report. Everything resolves through flake.lock, so this check fails the moment a
    # `nix flake update` moves a version the tree was built and measured against; bump the
    # literal here in the same commit, on purpose.
    pins = pkgs.runCommand "pins" { } ''
      fail=0
      cmp_pin() {
        if [ "$2" != "$3" ]; then
          echo "pin drift: $1 expected $2, got $3" >&2
          return 1
        fi
        printf '%s %s\n' "$1" "$3"
      }
      {
        # Self-test: the comparer must reject a version that is not the resolved one, so a
        # passing run proves the check can fail rather than only that it ran.
        if cmp_pin selftest 0.0.0 ${pkgs.python313.version} >/dev/null 2>&1; then
          echo "pin drift was not detected" >&2
          exit 1
        fi
        cmp_pin python 3.13.16 ${pkgs.python313.version} || fail=1
        cmp_pin nodejs 24.21.0 ${pkgs.nodejs_24.version} || fail=1
        cmp_pin pnpm 10.34.5 ${pkgs.pnpm_10.version} || fail=1
        cmp_pin openspec 1.14.1 ${pkgs.openspec.version} || fail=1
        cmp_pin openscad 2021.01-unstable-2026-07-20 ${pkgs.openscad-unstable.version} || fail=1
        cmp_pin nginx 1.30.6 ${pkgs.nginx.version} || fail=1
        cmp_pin rembg 2.0.85 ${ps.rembg.version} || fail=1
        cmp_pin onnxruntime 1.27.1 ${ps.onnxruntime.version} || fail=1
        cmp_pin manifold3d 3.5.4 ${ps.manifold3d.version} || fail=1
        cmp_pin shapely 2.1.2 ${ps.shapely.version} || fail=1
        cmp_pin ezdxf 1.4.4 ${ps.ezdxf.version} || fail=1
        cmp_pin svgpathtools 1.8.0 ${ps.svgpathtools.version} || fail=1
        cmp_pin trimesh 5.1.1 ${ps.trimesh.version} || fail=1
      } > "$out"
      test "$fail" -eq 0
    '';
  };
}
