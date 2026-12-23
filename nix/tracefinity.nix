{
  pkgs,
  config,
  ...
}:
# Tracefinity 0.12.0 (MIT) packaged from source: a Next.js standalone frontend, a Python 3.13
# backend environment, the pinned model weights, and the launcher that runs the three processes.
#
# Upstream ships no Nix files and no release tarball -- only a container image this host
# cannot run (no setuid for rootless podman). Everything here traces back to
# docs/research/tracefinity-packaging.md.
let
  version = "0.12.0";

  # The upstream tag plus our local patches: a stadium (capsule) finger slot -- the finger
  # pocket tooltrace draws, a tube with rounded ends (tooltrace-vs-tracefinity.md) -- the
  # bin-layout helpers (quarter-turn rotation snapping with a degree readout, Nest tools
  # with a parametric padding, Optimise layout), the brand rename that makes the HTML
  # title, header and setup/login copy say sporvaerk, the sporvaerk logo (icons in
  # public/ come from assets/logo/), the three-cutout palette (pill, rounded square,
  # sphere) drawn by dragging, with the ball dish reaching the cutout depth, and the cutout
  # parameter inspector (typed length/thickness/corner/rotation, glove-ready finger slot
  # defaults, a pixel-sized gizmo). They apply in order.
  src = pkgs.applyPatches {
    name = "tracefinity-${version}-src";
    src = pkgs.fetchFromGitHub {
      owner = "tracefinity";
      repo = "tracefinity";
      tag = version;
      hash = "sha256-ssmeycED1xsOBiuoFhIYO+AAcGqK8620BlagB5X9ZUE=";
    };
    patches = [
      ./../patches/tracefinity-stadium-finger-slot.patch
      ./../patches/tracefinity-bin-layout.patch
      ./../patches/tracefinity-brand-sporvaerk.patch
      ./../patches/tracefinity-logo-sporvaerk.patch
      ./../patches/tracefinity-cutouts.patch
      ./../patches/tracefinity-cutout-params.patch
      ./../patches/tracefinity-cutout-snap.patch
      ./../patches/tracefinity-editor-chips.patch
      ./../patches/tracefinity-depth-card.patch
      ./../patches/tracefinity-flow-strip.patch
      ./../patches/tracefinity-bin-undo.patch
      ./../patches/tracefinity-units.patch
      ./../patches/tracefinity-notch-symmetry.patch
      ./../patches/tracefinity-pinch-notch.patch
      ./../patches/tracefinity-cutout-centering.patch
      ./../patches/tracefinity-bin-independent-cutouts.patch
      ./../patches/tracefinity-cutout-limits.patch
      ./../patches/tracefinity-bin-cutout-handles.patch
      ./../patches/tracefinity-finger-channels.patch
      ./../patches/tracefinity-reference-scale.patch
      ./../patches/tracefinity-side-thickness.patch
      ./../patches/tracefinity-thickness-depth.patch
      ./../patches/tracefinity-core-dedupe.patch
      ./../patches/tracefinity-label-rotation-channel-limits.patch
      ./../patches/tracefinity-label-drag-channel-keepout.patch
      ./../patches/tracefinity-measure-snap-outline.patch
      ./../patches/tracefinity-cutout-click-selection.patch
      ./../patches/tracefinity-channel-regenerate.patch
      ./../patches/tracefinity-per-tool-card.patch
      ./../patches/tracefinity-cutout-params-bin.patch
      ./../patches/tracefinity-keyboard-shortcuts.patch
      ./../patches/tracefinity-tool-editor-shortcuts.patch
      ./../patches/tracefinity-panel-column.patch
      ./../patches/tracefinity-arrow-nudge.patch
      ./../patches/tracefinity-tool-editor-flip-keys.patch
      ./../patches/tracefinity-bin-sidebar-flow.patch
      ./../patches/tracefinity-help-tips-fluid-layout.patch
      ./../patches/tracefinity-recommended-cutouts.patch
      ./../patches/tracefinity-median-hand-basis.patch
      ./../patches/tracefinity-photo-fidelity.patch
      ./../patches/tracefinity-cutout-depth-panel.patch
      ./../patches/tracefinity-cutouts-in-the-packer.patch
      ./../patches/tracefinity-phone-camera.patch
      ./../patches/tracefinity-paper-not-found-notice.patch
      ./../patches/tracefinity-depth-profile.patch
    ];
  };

  # fetchPnpmDeps wants the package's own root: the lockfile lives under frontend/.
  frontendSrc = pkgs.runCommandLocal "tracefinity-frontend-src" { } ''
    mkdir -p $out
    cp -r ${src}/frontend/. $out/
    chmod -R u+w $out
    # the sporvaerk logo set (assets/logo): browser icons and the header mark; the upstream
    # favicon.svg is deleted by the logo patch
    install -m 0644 ${../assets/logo}/favicon.ico $out/public/favicon.ico
    install -m 0644 ${../assets/logo}/favicon-32.png $out/public/favicon-32.png
    install -m 0644 ${../assets/logo}/icon-96.png $out/public/icon-96.png
    install -m 0644 ${../assets/logo}/apple-touch-icon.png $out/public/apple-touch-icon.png
  '';

  # Shared by the frontend build and the frontend unit-test check.
  frontendPnpmDeps = pkgs.fetchPnpmDeps {
    pname = "tracefinity-frontend";
    inherit version;
    src = frontendSrc;
    pnpm = pkgs.pnpm_10;
    fetcherVersion = 4;
    hash = "sha256-xmwiFMU3XzW+ICTH6vC6xtd6GXfXj7F71SVV8r42dF0=";
  };

  frontend = pkgs.stdenv.mkDerivation {
    pname = "tracefinity-frontend";
    inherit version;
    src = frontendSrc;

    nativeBuildInputs = [
      pkgs.nodejs_24
      pkgs.pnpmConfigHook
      pkgs.pnpm_10
    ];

    pnpmDeps = frontendPnpmDeps;

    env = {
      # Relative API URLs: the browser talks to nginx on the same origin.
      NEXT_PUBLIC_API_URL = "";
      NEXT_TELEMETRY_DISABLED = "1";
      # package.json pins `pnpm@10.29.2`; pnpm 10 would try to download that version from the
      # registry inside the sandbox. Run with the pnpm nixpkgs provides instead.
      npm_config_manage_package_manager_versions = "false";
    };

    buildPhase = ''
      runHook preBuild
      export HOME=$TMPDIR
      pnpm run build
      runHook postBuild
    '';

    installPhase = ''
      runHook preInstall
      mkdir -p $out
      cp -r .next/standalone/. $out/
      mkdir -p $out/.next
      cp -r .next/static $out/.next/static
      if [ -d public ]; then cp -r public $out/public; fi
      runHook postInstall
    '';
  };

  # Python 3.13, not upstream's 3.12: the channel's default is 3.14 and its python313 closure
  # is fully substituted from cache.nixos.org, while python312 artifacts (onnxruntime, opencv,
  # scikit-image...) are not built by Hydra for this pin and would compile from source.
  #
  # The backend's third-party imports (grep of backend/app): bcrypt cv2 fastapi httpx numpy
  # PIL pydantic pydantic_settings shapely starlette, plus the lazily imported rembg,
  # onnxruntime, trimesh and manifold3d. Absent on purpose: torch/transparent-background
  # (they belong to `inspyrenet`, not in the packaged tracer set) and google-genai (the
  # Gemini path, lazily imported; it drags grpcio and proto-plus into the closure).
  backendDeps =
    ps: with ps; [
      aiofiles
      bcrypt
      cryptography
      fastapi
      httpx
      manifold3d
      numpy
      onnxruntime
      opencv4
      pillow
      pillow-heif
      pydantic
      pydantic-settings
      python-multipart
      rembg
      shapely
      trimesh
      uvicorn
    ];
  pythonEnv = pkgs.python313.withPackages backendDeps;
  # Same closure plus pytest, for checks that exercise the backend modules directly.
  testEnv = pkgs.python313.withPackages (ps: backendDeps ps ++ [ ps.pytest ]);

  # Fixed-output derivations: the exact files rembg would download at first use, pinned by
  # sha256 and cross-checked against upstream's md5 table below.
  models = {
    u2netp = pkgs.fetchurl {
      name = "u2netp.onnx";
      url = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx";
      hash = "sha256-MJyEaSWN2nQnk9zg6+qObdOTF0+Jk0cz7MixTHb03dg=";
    };
    isnet-general-use = pkgs.fetchurl {
      name = "isnet-general-use.onnx";
      url = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx";
      hash = "sha256-YJIOmcRUZPK6V77irQjJGaUrv4UnOelpR/u0NYwNlko=";
    };
    birefnet-general-lite = pkgs.fetchurl {
      name = "birefnet-general-lite.onnx";
      url = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx";
      hash = "sha256-VgACQ3b1cqVXhwpesK+x5ZYWNr704eIhMgJUZ9DwMzM=";
    };
  };

  # Named after the rembg session names, which are the files' basenames in the state dir.
  modelsDir = pkgs.runCommand "tracefinity-models" { } ''
    mkdir -p $out
    cp ${models.u2netp} $out/u2netp.onnx
    cp ${models.isnet-general-use} $out/isnet-general-use.onnx
    cp ${models.birefnet-general-lite} $out/birefnet-general-lite.onnx
    chmod u+w $out/*.onnx
    cd $out
    printf '%s  %s\n' \
      "8e83ca70e441ab06c318d82300c84806" "u2netp.onnx" \
      "fc16ebd8b0c10d971d3513d564d01e29" "isnet-general-use.onnx" \
      "4fab47adc4ff364be1713e97b7e66334" "birefnet-general-lite.onnx" | md5sum -c -
  '';

  launcher = pkgs.writeShellApplication {
    name = "tracefinity";
    runtimeInputs = [
      pkgs.bash
      pkgs.coreutils
      pkgs.diffutils
    ];
    text = ''
      export TRACEFINITY_VERSION="${version}"
      export TRACEFINITY_FRONTEND="${frontend}"
      export TRACEFINITY_BACKEND="${src}/backend"
      export TRACEFINITY_PYTHON="${pythonEnv}/bin/python"
      export TRACEFINITY_NGINX="${pkgs.nginx}/bin/nginx"
      export TRACEFINITY_NODE="${pkgs.nodejs_24}/bin/node"
      export TRACEFINITY_MODELS="${modelsDir}"
    ''
    + builtins.readFile ./tracefinity-launcher.sh;
  };

  fixture = ./../tests/fixtures/a4-tool.jpg;
in
{
  packages = {
    tracefinity = launcher;
    tracefinity-backend = pythonEnv;
    tracefinity-frontend = frontend;
    tracefinity-models = modelsDir;
  };

  apps.tracefinity = {
    type = "app";
    program = "${launcher}/bin/tracefinity";
    meta.description = "Tracefinity ${version}: photos to traced tool outlines, Gridfinity bins";
  };

  checks = {
    unit-backend-imports =
      pkgs.runCommand "unit-backend-imports"
        {
          nativeBuildInputs = [ pythonEnv ];
        }
        ''
          cd ${src}/backend
          # rembg imports pymatting, which imports numba with cache=True: numba refuses to cache a
          # function whose source lives in the read-only store unless NUMBA_CACHE_DIR points somewhere
          # writable (the launcher sets the same two variables under its data dir).
          export NUMBA_CACHE_DIR="$TMPDIR/numba" HOME="$TMPDIR/home"
          mkdir -p "$NUMBA_CACHE_DIR" "$HOME"
          PYTHONDONTWRITEBYTECODE=1 python - <<'PY'
          import importlib
          for mod in ["fastapi", "uvicorn", "cv2", "numpy", "shapely", "trimesh", "onnxruntime", "rembg", "manifold3d", "PIL", "bcrypt", "cryptography", "httpx", "pydantic_settings"]:
              m = importlib.import_module(mod)
              print("imported", mod, getattr(m, "__version__", ""))
          import importlib.metadata as md
          mv = md.version("manifold3d")
          major = int(mv.split(".")[0])
          assert major < 4, f"manifold3d must stay <4, got {mv}"
          print("manifold3d", mv)
          from rembg import new_session
          import inspect
          print("rembg new_session", inspect.signature(new_session))
          PY
          touch $out
        '';

    # The command surface: --help is informative and side-effect free, --version names the pin.
    tracefinity-surface =
      pkgs.runCommand "tracefinity-surface"
        {
          nativeBuildInputs = [
            pkgs.bash
            pkgs.coreutils
            pkgs.gnugrep
          ];
        }
        ''
          export HOME=$TMPDIR
          work="$(mktemp -d)"
          cd "$work"

          ${launcher}/bin/tracefinity --help > help.txt
          grep -q -- '--data-dir' help.txt
          grep -q -- '--port' help.txt
          grep -q -- '--host' help.txt
          # birefnet-lite first: it is the primary/default tracer (the best local CPU model)
          grep -q 'TRACERS="birefnet-lite,isnet"' ${launcher}/bin/tracefinity
          ${launcher}/bin/tracefinity --help --data-dir "$work/never-created" > /dev/null
          test ! -e "$work/never-created"
          ${launcher}/bin/tracefinity --data-dir "$work/never-created" --help > /dev/null
          test ! -e "$work/never-created"
          ${launcher}/bin/tracefinity --version | grep -q '${version}'
          if ${launcher}/bin/tracefinity --bogus 2> err.txt; then
            echo "unknown argument accepted" >&2; exit 1
          fi
          grep -q 'unknown argument' err.txt
          # --host is an IPv4 literal or nothing: a hostname would make the bind wait on DNS
          for bad in localhost 127.0.0 127.0.0.256 '0.0.0.0;id' "0.0.0.0:80"; do
            if ${launcher}/bin/tracefinity --host "$bad" 2> err.txt; then
              echo "bad --host accepted: $bad" >&2; exit 1
            fi
            grep -q 'must be an IPv4 address' err.txt
          done
          # the three-cutout palette is in the bundle (the build compiled the patched TS):
          # pill, rounded square, sphere, drawn by dragging
          grep -rq 'Rounded square' ${frontend}
          grep -rq 'Pill' ${frontend}
          grep -rq 'Sphere' ${frontend}
          # the bin-layout patch is in the bundle: the Nest button, the Padding control and
          # the live rotation readout
          grep -rq 'Nest tools' ${frontend}
          grep -rq 'Optimise layout' ${frontend}
          grep -rq 'rotate-readout' ${frontend}
          # the measure-snap patch is in the bundle: the straight axis guide's test id
          grep -rq 'tool-axis' ${frontend}
          # the brand rename is in the bundle: the pages say sporvaerk, no Tracefinity is left
          grep -rq 'Welcome to sporvaerk' ${frontend}
          if grep -rq 'Tracefinity' ${frontend}; then
            echo "the Tracefinity brand is still in the frontend" >&2; exit 1
          fi
          # the sporvaerk logo set: header mark, tab icon and touch icon in the static dir
          grep -rq 'icon-96.png' ${frontend}
          # the phone camera app: the capture attribute in the compiled bundle and the
          # capture page's own copy for a phone without a live camera
          grep -rq 'capture:"environment"' ${frontend}
          grep -rq 'No live preview' ${frontend}
          # a photo whose paper was not found says so, and the phone camera app is told
          # to leave a gap of table around the sheet
          grep -rq 'find the paper in this photo' ${frontend}
          grep -rq 'small gap of table around the sheet' ${frontend}
          # the pocket floor follows the tool's thickness along an axis: the profile card
          # names the axis and the number of levels the profile asks for
          grep -rq 'depth-profile' ${frontend}
          grep -rq 'Profile axis' ${frontend}
          test -f ${frontend}/public/favicon.ico
          test -f ${frontend}/public/favicon-32.png
          test -f ${frontend}/public/apple-touch-icon.png
          test ! -e ${frontend}/public/favicon.svg
          echo "PASS help is side-effect free, version names ${version}, unknown arguments refused, --host takes an IPv4 literal only, three cutouts drawn by dragging, birefnet-lite default tracer, nest, optimise layout, rotation readout, the sporvaerk brand and logo shipped" > $out
        '';

    # The stadium finger slot patch: schema, capsule profile, cutter, chamfer, bin volume.
    unit-tracefinity-stadium =
      pkgs.runCommand "unit-tracefinity-stadium"
        {
          nativeBuildInputs = [ testEnv ];
        }
        ''
          cp -r ${src}/backend backend
          chmod -R u+w backend
          export HOME=$TMPDIR
          export PYTHONPATH=$TMPDIR/backend
          pytest -q -p no:cacheprovider ${./../tests/test_tracefinity_stadium.py} | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';

    # The three cutouts: rounded square cutter/chamfer, the ball dish reaching the cutout
    # depth (capped at its diameter), the rotation direction, a bin with all three.
    unit-tracefinity-cutouts =
      pkgs.runCommand "unit-tracefinity-cutouts"
        {
          nativeBuildInputs = [ testEnv ];
        }
        ''
          cp -r ${src}/backend backend
          chmod -R u+w backend
          export HOME=$TMPDIR
          export PYTHONPATH=$TMPDIR/backend
          pytest -q -p no:cacheprovider ${./../tests/test_tracefinity_cutouts.py} ${./../tests/test_tracefinity_channels.py} ${./../tests/test_tracefinity_reference.py} ${./../tests/test_tracefinity_thickness.py} ${./../tests/test_tracefinity_depth_profile.py} ${./../tests/test_tracefinity_core.py} | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';

    # The nest packer: schema bounds, grid formula with padding, quarter-turn rotations,
    # padding between pockets and to the wall, determinism.
    unit-tracefinity-nesting =
      pkgs.runCommand "unit-tracefinity-nesting"
        {
          nativeBuildInputs = [ testEnv ];
        }
        ''
          cp -r ${src}/backend backend
          chmod -R u+w backend
          export HOME=$TMPDIR
          export PYTHONPATH=$TMPDIR/backend
          pytest -q -p no:cacheprovider ${./../tests/test_tracefinity_nesting.py} | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';

    # Photo fidelity on the way in: an untouched upload stored byte-for-byte, a 12 MP photo
    # at its own resolution, JPEG re-encode at 4:4:4 q95, the corrected photo lossless (PNG).
    unit-tracefinity-photo-fidelity =
      pkgs.runCommand "unit-tracefinity-photo-fidelity"
        {
          nativeBuildInputs = [ testEnv ];
        }
        ''
          cp -r ${src}/backend backend
          chmod -R u+w backend
          export HOME=$TMPDIR
          export PYTHONPATH=$TMPDIR/backend
          pytest -q -p no:cacheprovider ${./../tests/test_tracefinity_photo_fidelity.py} | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';

    # The bin-layout patch's frontend tests: quarter-turn snapping, padding in the fit
    # margin, the sidebar Padding control and Nest button, the rotation readout toolbar.
    unit-tracefinity-frontend = pkgs.stdenv.mkDerivation {
      pname = "tracefinity-frontend-tests";
      inherit version;
      src = frontendSrc;
      nativeBuildInputs = [
        pkgs.nodejs_24
        pkgs.pnpmConfigHook
        pkgs.pnpm_10
      ];
      pnpmDeps = frontendPnpmDeps;
      env = {
        NEXT_TELEMETRY_DISABLED = "1";
        npm_config_manage_package_manager_versions = "false";
      };
      buildPhase = ''
        runHook preBuild
        export HOME=$TMPDIR
        pnpm exec vitest run \
          src/lib/rotation.test.ts \
          src/lib/reference.test.ts \
          src/lib/thickness.test.ts \
          src/lib/pocketDepth.test.ts \
          src/lib/depthProfile.test.ts \
          src/lib/imageEditor.test.ts \
          src/lib/toolOutline.test.ts \
          src/components/ReferenceScaleEditor.test.tsx \
          src/lib/labels.test.ts \
          src/lib/api.test.ts \
          src/components/ThicknessDialog.test.tsx \
          src/lib/cutouts.test.ts \
          src/lib/placedTools.test.ts \
          src/lib/shortcuts.test.ts \
          src/lib/nudge.test.ts \
          src/lib/recommendedCutouts.test.ts \
          src/lib/units.test.ts \
          src/components/UnitToggle.test.tsx \
          src/lib/binPadding.test.ts \
        src/lib/padding.test.ts \
          src/components/BinConfigurator.padding.test.tsx \
          src/components/BinConfigurator.clearance.test.tsx \
          src/components/PlacedToolsCard.test.tsx \
          src/components/FlowStrip.test.tsx \
          src/hooks/useBinHistory.test.ts \
          src/components/BinConfigurator.optimise.test.tsx \
          src/components/AuthGate.test.tsx \
          src/components/BinEditorToolbar.rotation.test.tsx \
          src/components/BinEditor.test.tsx \
          src/components/BinEditor.holeDrag.test.tsx \
          src/components/BinEditor.cutoutHandles.test.tsx \
          src/components/BinEditor.cutoutClick.test.tsx \
          src/components/BinEditor.cutoutParams.test.tsx \
          src/components/BinEditor.shortcuts.test.tsx \
          src/components/BinEditor.nudge.test.tsx \
          src/components/HelpTip.test.tsx \
          src/components/CutoutCoach.test.tsx \
          src/components/ToolEditor.coach.test.tsx \
          src/components/ToolEditor.shortcuts.test.tsx \
          src/hooks/__tests__/useHistory.test.ts \
          src/components/BinEditor.channels.test.tsx \
          src/components/BinEditor.rotation.test.tsx \
          src/components/BinEditor.labels.test.tsx \
          src/components/BinEditorToolbar.depth.test.tsx \
          src/components/BinConfigurator.test.ts \
          src/components/BinConfigurator.depth.test.tsx \
          src/components/ToolEditor.test.tsx \
          'src/app/bins/[id]/page.test.tsx' \
          'src/app/bins/[id]/page.channels.test.tsx' \
          'src/app/trace/[id]/page.test.tsx' \
          'src/app/tools/[id]/page.test.tsx' \
          src/lib/camera.test.ts \
          src/components/CameraInput.test.tsx \
          src/components/ImageUploader.test.tsx \
          src/app/trace/page.test.tsx \
          src/lib/gridSize.test.ts | tee vitest.log
        test ''${PIPESTATUS[0]} -eq 0
        runHook postBuild
      '';
      installPhase = ''
        runHook preInstall
        mkdir -p $out
        cp vitest.log $out/log
        runHook postInstall
      '';
    };

    # End to end: boot on loopback with no network, trace the fixture photo with the local
    # model, save the tool, generate a bin, then stop and assert no child survived.
    e2e-tracefinity =
      pkgs.runCommand "e2e-tracefinity"
        {
          nativeBuildInputs = [
            pkgs.bash
            pkgs.coreutils
            pkgs.procps
            pkgs.gnugrep
            pythonEnv
          ];
        }
        ''
          export HOME=$TMPDIR
          # lets the e2e compare the bin Tracefinity auto-sizes with layout's bin_cells prediction
          export PYTHONPATH="${config.packages.sporvaerk-py-src}"
          # lets the e2e measure the pocket the generator cuts (smoothed outline + clearance)
          export TRACEFINITY_BACKEND_SRC="${src}/backend"
          bash ${./../tests/e2e.sh} ${launcher}/bin/tracefinity ${pythonEnv}/bin/python ${./../tests/e2e-tracefinity.py} ${fixture} | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';
  };
}
