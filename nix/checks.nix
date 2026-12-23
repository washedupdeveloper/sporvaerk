{
  root,
  pkgs,
  config,
  ...
}:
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

    # The NixOS module phoenix imports (M7b), evaluated against this flake's nixpkgs pin: the
    # rendered unit keeps its state in StateDirectory=tracefinity, is ordered after
    # network.target, runs the launcher with the data dir and port, and gates "started" on
    # /health; the option defaults off and the port reaches both the launcher and the probe.
    unit-nixos-module =
      let
        module = import ./tracefinity-module.nix { launcher = config.packages.tracefinity; };
        evalWith =
          port:
          (import (pkgs.path + "/nixos/lib/eval-config.nix") {
            system = pkgs.stdenv.hostPlatform.system;
            modules = [
              module
              {
                services.sporvaerk.tracefinity = {
                  enable = true;
                  inherit port;
                };
              }
            ];
          }).config;
        at3000 = evalWith 3000;
        at3100 = evalWith 3100;
        nativeUnit =
          (import (pkgs.path + "/nixos/lib/eval-config.nix") {
            system = pkgs.stdenv.hostPlatform.system;
            modules = [
              module
              {
                services.sporvaerk.tracefinity = {
                  enable = true;
                  authMode = "native";
                };
              }
            ];
          }).config.systemd.units."sporvaerk-tracefinity.service".text;
        # 0.0.0.0 with a login and setup closed: the one shape that may face the LAN.
        lanConfig =
          (import (pkgs.path + "/nixos/lib/eval-config.nix") {
            system = pkgs.stdenv.hostPlatform.system;
            modules = [
              module
              {
                services.sporvaerk.tracefinity = {
                  enable = true;
                  host = "0.0.0.0";
                  authMode = "native";
                  authSetupEnabled = false;
                };
              }
            ];
          }).config;
        lanUnit = lanConfig.systemd.units."sporvaerk-tracefinity.service".text;
        failedAssertions =
          settings:
          let
            cfg =
              (import (pkgs.path + "/nixos/lib/eval-config.nix") {
                system = pkgs.stdenv.hostPlatform.system;
                modules = [
                  module
                  {
                    services.sporvaerk.tracefinity = settings // {
                      enable = true;
                    };
                  }
                ];
              }).config;
          in
          # only this module's assertions: the bare eval also reports the missing boot loader
          map (a: a.message) (
            builtins.filter (
              a: !a.assertion && pkgs.lib.hasInfix "services.sporvaerk.tracefinity" a.message
            ) cfg.assertions
          );
        openOnLan = failedAssertions {
          host = "0.0.0.0";
        };
        setupOpenOnLan = failedAssertions {
          host = "0.0.0.0";
          authMode = "native";
        };
        loopbackOpen = failedAssertions { };
        unit = at3000.systemd.units."sporvaerk-tracefinity.service".text;
        altUnit = at3100.systemd.units."sporvaerk-tracefinity.service".text;
        waitScript = at3000.systemd.services.sporvaerk-tracefinity.serviceConfig.ExecStartPost;
        altScript = at3100.systemd.services.sporvaerk-tracefinity.serviceConfig.ExecStartPost;
        off =
          (import (pkgs.path + "/nixos/lib/eval-config.nix") {
            system = pkgs.stdenv.hostPlatform.system;
            modules = [ module ];
          }).config;
        offHasUnit = off.systemd.services ? sporvaerk-tracefinity;
      in
      pkgs.runCommand "unit-nixos-module" { } ''
        cat > unit <<'UNIT'
        ${unit}
        UNIT
        grep -q '^StateDirectory=tracefinity$' unit
        grep -q '^After=.*network\.target' unit
        grep -qE '^ExecStart=.*/bin/tracefinity --data-dir /var/lib/tracefinity --port 3000 --host 127\.0\.0\.1$' unit
        grep -qF 'ExecStartPost=${waitScript}' unit
        grep -q 'http://127.0.0.1:3000/health' ${waitScript}
        grep -q '^DynamicUser=true$' unit
        grep -q '^WantedBy=multi-user.target$' unit
        grep -q 'AUTH_MODE=open' unit
        cat > unit-native <<'UNIT'
        ${nativeUnit}
        UNIT
        grep -q 'AUTH_MODE=native' unit-native

        cat > unit-alt <<'UNIT'
        ${altUnit}
        UNIT
        cat > unit-lan <<'UNIT'
        ${lanUnit}
        UNIT
        grep -q 'AUTH_MODE=native' unit-lan
        grep -q 'AUTH_SETUP_ENABLED=false' unit-lan
        grep -qE '^ExecStart=.*--host 0\.0\.0\.0$' unit-lan
        grep -q 'AUTH_SETUP_ENABLED=true' unit
        # the assertions: 0.0.0.0 under open auth, and 0.0.0.0 with setup still open, are
        # refused; loopback under open auth (the default) is not.
        ${
          if builtins.length openOnLan != 2 then
            "echo 'open auth and open setup on 0.0.0.0 were not both refused' >&2; exit 1"
          else
            ""
        }
        ${
          if builtins.length setupOpenOnLan != 1 then
            "echo 'open setup on 0.0.0.0 was not refused' >&2; exit 1"
          else
            ""
        }
        ${if builtins.length loopbackOpen != 0 then "echo 'loopback open was refused' >&2; exit 1" else ""}
        cat > refused.txt <<'REFUSED'
        ${builtins.concatStringsSep "" openOnLan}
        REFUSED
        grep -q 'AUTH_MODE' refused.txt
        echo '${builtins.head setupOpenOnLan}' | grep -q 'authSetupEnabled'
        grep -qE '^ExecStart=.*--port 3100 --host 127\.0\.0\.1$' unit-alt
        grep -q 'http://127.0.0.1:3100/health' ${altScript}
        ${if offHasUnit then "echo 'the unit exists without enable' >&2; exit 1" else ""}
        echo "PASS StateDirectory, After, ExecStart, ExecStartPost /health, DynamicUser, WantedBy; authMode open default and native override; port option; disabled by default; host 127.0.0.1 default and 0.0.0.0 only with native auth and setup closed" > $out
      '';
  };
}
