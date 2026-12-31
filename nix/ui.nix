# The front end: Svelte 5 + Vite, built to static assets with pnpm from the flake's pin.
#
# Its own derivation so a UI edit rebuilds the assets and not the Rust binary. The pnpm
# dependencies are a separate fixed-output derivation (`fetchPnpmDeps`) hashed from the
# lockfile, so a source edit re-installs nothing.
{ pkgs, config, ... }:
let
  version = "0.1.0";

  # Only what the pnpm build reads.
  src = pkgs.lib.fileset.toSource {
    root = ../ui;
    fileset = pkgs.lib.fileset.unions [
      ../ui/package.json
      ../ui/pnpm-lock.yaml
      ../ui/index.html
      ../ui/tsconfig.json
      ../ui/svelte.config.js
      ../ui/vite.config.ts
      ../ui/.npmrc
      ../ui/src
    ];
  };

  # The installed dependency tree: hashed from the lockfile, built once and substituted.
  pnpmDeps = pkgs.fetchPnpmDeps {
    pname = "sporvaerk-ui";
    inherit version src;
    pnpm = pkgs.pnpm_10;
    fetcherVersion = 4;
    hash = "sha256-T+jA5gnp6LiczkVHNa6LNnnRSvF464XMAzcfxPwds4k=";
  };

  ui = pkgs.stdenv.mkDerivation {
    pname = "sporvaerk-ui";
    inherit version src;

    nativeBuildInputs = [
      pkgs.nodejs_24
      pkgs.pnpmConfigHook
      pkgs.pnpm_10
    ];

    inherit pnpmDeps;

    # pnpm 10 would fetch the packageManager version from the registry inside the sandbox;
    # .npmrc sets manage-package-manager-versions=false, and HOME must be writable.
    env = {
      HOME = "/build/home";
      npm_config_manage_package_manager_versions = "false";
    };

    buildPhase = ''
      runHook preBuild
      pnpm run build
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      mkdir -p $out
      cp -r dist/. $out/
      runHook postInstall
    '';
  };
in
{
  packages = {
    inherit ui;
    ui-pnpm-deps = pnpmDeps;

    # Seed a demo database through the API: three tools carrying the real traced outlines
    # shipped as fixtures (their points are millimetres in the tool's own frame).
    demo-seed = pkgs.writeShellApplication {
      name = "sporvaerk-demo-seed";
      runtimeInputs = [
        pkgs.curl
        pkgs.jq
      ];
      text = ''
        base="''${1:-http://127.0.0.1:8787}"
        for name in legacy-104x17 legacy-120x20 legacy-98x66; do
          pts=$(jq -c --arg n "$name" '[.[] | select(.name == $n)][0].points' ${../ui/src/lib/samples.json})
          if [ "$pts" = "null" ]; then echo "fixture $name missing" >&2; exit 1; fi
          curl -fsS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d "$(jq -nc --arg n "$name" --argjson p "$pts" '{name: $n, thickness_mm: 20, outline: $p}')" > /dev/null
          echo "seeded $name"
        done
        echo "done: $base has $(curl -fsS "$base/api/tools" | jq length) tools"
      '';
    };
  };

  apps.serve = {
    type = "app";
    program = toString (
      pkgs.writeShellScript "sporvaerk-serve" ''
        # Flags passed after `--` reach the binary; without them it listens on 8787 with a
        # database in the working directory. --ui-dir is always ours: this app is the UI.
        has_ui=0
        for a in "$@"; do
          [ "$a" = "--ui-dir" ] && has_ui=1
        done
        if [ "$has_ui" = 1 ]; then
          exec ${config.packages.backend}/bin/sporvaerk "$@"
        else
          exec ${config.packages.backend}/bin/sporvaerk "$@" --ui-dir ${ui}
        fi
      ''
    );
    meta.description = "sporvaerk with its UI: the binary, the built SPA and a SQLite file";
  };

  checks = {
    # The pure logic: stations, outlines, the three-step flow and the 3D view's camera numbers
    # (vitest, node environment), plus svelte-check so the components are type-checked.
    ui-tests = pkgs.stdenv.mkDerivation {
      pname = "sporvaerk-ui-tests";
      inherit version src;

      nativeBuildInputs = [
        pkgs.nodejs_24
        pkgs.pnpmConfigHook
        pkgs.pnpm_10
      ];

      inherit pnpmDeps;

      env = {
        HOME = "/build/home";
        npm_config_manage_package_manager_versions = "false";
      };

      buildPhase = ''
        runHook preBuild
        pnpm test
        pnpm check
        runHook postBuild
      '';

      installPhase = ''
        mkdir -p $out
        echo "PASS vitest: parseStations, formatDepths, parseOutline, outlineBox, formatBinInfo, orderCorners, outlinePaths, viewPosition, fitDistance, orbitLimits, gridFor, traceSummary, sizeLabel, toolCardMeta, whenLabel, filterTools, scaleSummary, traceSummaryLine, outlineSummary, outlineActionRow, showCandidatePicker, scaleViewLabel, chordLabel, ariaShortcut, midpoints, pressTarget, editCursor, pushTrail, backFrom, backLabel, stopLabel, viewStops, backTargetFor, trashLabel, cleanName, shouldRename, parseGrid, placedPoints, clampPlacements, parsePlacements, gridFor, addPlacement, snapPlacement, nudgePlacement, sameBoard, binBody, binnableTools, buildToolRows, toggleToolInBin, selectToolRow, removeToolFromBoard, startFromTrace, startFromNewBin, edgeOverlay, recolorOverlay, dimensionsSummary, depthSlider, parseMaxDepth, sliderValue; svelte-check clean" > $out/result
      '';
    };

    # The static build contains the app shell, the three-step trace workflow and the bin step;
    # the strings prove the bundle is this UI and not an empty placeholder.
    ui-build = pkgs.runCommand "ui-build" { } ''
      test -f ${ui}/index.html
      test -d ${ui}/assets
      grep -q "<title>sporvaerk</title>" ${ui}/index.html
      grep -Fq "Drop a photo of your tools" ${ui}/assets/*.js
      grep -Fq "Upload photo" ${ui}/assets/*.js
      grep -Fq "No tools yet" ${ui}/assets/*.js
      grep -rq -- "--accent: #ff8a3d" ${ui}/assets/*.css
      grep -rq "/api/tools" ${ui}/assets/*.js
      grep -rq "/outline" ${ui}/assets/*.js
      grep -rq "/api/traces" ${ui}/assets/*.js
      grep -rq "Apply paper scale" ${ui}/assets/*.js
      grep -rq "Caliper measure" ${ui}/assets/*.js
      grep -rq "Generate bin" ${ui}/assets/*.js
      grep -Fq "Scroll to zoom about the cursor" ${ui}/assets/*.js
      grep -Fq "show the mask overlay" ${ui}/assets/*.js
      grep -Fq "Outline smoothing" ${ui}/assets/*.js
      grep -Fq "enforce symmetry" ${ui}/assets/*.js
      grep -Fq "nav-back" ${ui}/assets/*.js
      grep -Fq "to trash" ${ui}/assets/*.js
      grep -Fq "Empty trash" ${ui}/assets/*.js
      grep -Fq "rename-input-" ${ui}/assets/*.js
      grep -Fq "outline-actions" ${ui}/assets/*.js
      grep -Fq "/mask" ${ui}/assets/*.js
      grep -Fq "edge-overlay" ${ui}/assets/*.js
      grep -Fq "Bin settings" ${ui}/assets/*.js
      grep -Fq "drawer-toggle" ${ui}/assets/*.js
      grep -Fq 'role="tooltip"' ${ui}/assets/*.js
      grep -Fq "Stacking lip" ${ui}/assets/*.js
      grep -Fq -- "-slider" ${ui}/assets/*.js
      grep -Fq "plane-pill" ${ui}/assets/*.js
      grep -Fq "Recenter" ${ui}/assets/*.js
      echo "PASS ui bundle carries the three-step workflow, both scale paths, the bin panel and the 3D view" > $out
    '';
  };
}
