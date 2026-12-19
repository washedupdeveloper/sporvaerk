{ root, pkgs, ... }:
let
  # A writable copy of the tracked tree. `root` is lexical `./.` in flake.nix, so it is the
  # flake's own source; interpolating it is a plain store-path reference.
  src = pkgs.runCommandLocal "toolgrid-src" { } ''
    mkdir -p $out
    cp -r ${root}/. $out/
    chmod -R u+w $out
  '';
in
{
  checks.openspec =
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
}
