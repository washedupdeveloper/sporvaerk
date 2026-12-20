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

  # The upstream tag plus our local patch: a stadium (capsule) finger slot -- the finger
  # pocket tooltrace draws, a tube with rounded ends (tooltrace-vs-tracefinity.md).
  src = pkgs.applyPatches {
    name = "tracefinity-${version}-src";
    src = pkgs.fetchFromGitHub {
      owner = "tracefinity";
      repo = "tracefinity";
      tag = version;
      hash = "sha256-ssmeycED1xsOBiuoFhIYO+AAcGqK8620BlagB5X9ZUE=";
    };
    patches = [ ./../patches/tracefinity-stadium-finger-slot.patch ];
  };

  # fetchPnpmDeps wants the package's own root: the lockfile lives under frontend/.
  frontendSrc = pkgs.runCommandLocal "tracefinity-frontend-src" { } ''
    mkdir -p $out
    cp -r ${src}/frontend/. $out/
    chmod -R u+w $out
  '';

  frontend = pkgs.stdenv.mkDerivation (finalAttrs: {
    pname = "tracefinity-frontend";
    inherit version;
    src = frontendSrc;

    nativeBuildInputs = [
      pkgs.nodejs_24
      pkgs.pnpmConfigHook
      pkgs.pnpm_10
    ];

    pnpmDeps = pkgs.fetchPnpmDeps {
      inherit (finalAttrs) pname version src;
      pnpm = pkgs.pnpm_10;
      fetcherVersion = 4;
      hash = "sha256-xmwiFMU3XzW+ICTH6vC6xtd6GXfXj7F71SVV8r42dF0=";
    };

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
  });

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

  # `tracefinity-local`: the launcher with tool naming pointed at the local llama.cpp
  # endpoint (docs/usage-llm.md). llama-server serves no Ollama `/api/chat`, so the
  # `openrouter` provider (any OpenAI-compatible chat-completions URL that accepts image
  # parts) is used; every variable can still be overridden from the environment.
  tracefinity-local = pkgs.writeShellApplication {
    name = "tracefinity-local";
    text = ''
      export TOOL_LABEL_PROVIDER="''${TOOL_LABEL_PROVIDER:-openrouter}"
      export OPENROUTER_API_KEY="''${OPENROUTER_API_KEY:-local-key-not-needed}"
      export OPENROUTER_URL="''${OPENROUTER_URL:-http://127.0.0.1:8090/v1/chat/completions}"
      export OPENROUTER_LABEL_MODEL="''${OPENROUTER_LABEL_MODEL:-models/Qwen3VL-4B-Instruct-Q4_K_M.gguf}"
      if [ "''${1:-}" = "--print-naming-env" ]; then
        echo "TOOL_LABEL_PROVIDER=$TOOL_LABEL_PROVIDER"
        echo "OPENROUTER_URL=$OPENROUTER_URL"
        echo "OPENROUTER_LABEL_MODEL=$OPENROUTER_LABEL_MODEL"
        echo "OPENROUTER_API_KEY set (''${#OPENROUTER_API_KEY} chars)"
        exit 0
      fi
      exec ${launcher}/bin/tracefinity "$@"
    '';
  };
in
{
  packages = {
    inherit tracefinity-local;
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

  apps.tracefinity-local = {
    type = "app";
    program = "${tracefinity-local}/bin/tracefinity-local";
    meta.description = "Tracefinity with tool naming through the local llama.cpp endpoint (http://127.0.0.1:8090/v1)";
  };

  checks = {
    # The `tracefinity-local` wrapper: naming env defaults, overridable, nothing booted.
    tracefinity-local-surface =
      pkgs.runCommand "tracefinity-local-surface"
        {
          nativeBuildInputs = [ tracefinity-local ];
        }
        ''
          tracefinity-local --print-naming-env > $out
          grep -q "^TOOL_LABEL_PROVIDER=openrouter$" $out
          grep -q "^OPENROUTER_URL=http://127.0.0.1:8090/v1/chat/completions$" $out
          grep -q "^OPENROUTER_LABEL_MODEL=models/Qwen3VL-4B-Instruct-Q4_K_M.gguf$" $out
          grep -q "^OPENROUTER_API_KEY set (" $out
          TOOL_LABEL_PROVIDER=none OPENROUTER_URL=http://127.0.0.1:9999/v1/chat/completions \
            tracefinity-local --print-naming-env > override.txt
          grep -q "^TOOL_LABEL_PROVIDER=none$" override.txt
          grep -q "^OPENROUTER_URL=http://127.0.0.1:9999/v1/chat/completions$" override.txt
          echo "PASS tracefinity-local sets the naming defaults and respects overrides" >> $out
        '';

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
          ${launcher}/bin/tracefinity --help --data-dir "$work/never-created" > /dev/null
          test ! -e "$work/never-created"
          ${launcher}/bin/tracefinity --data-dir "$work/never-created" --help > /dev/null
          test ! -e "$work/never-created"
          ${launcher}/bin/tracefinity --version | grep -q '${version}'
          if ${launcher}/bin/tracefinity --bogus 2> err.txt; then
            echo "unknown argument accepted" >&2; exit 1
          fi
          grep -q 'unknown argument' err.txt
          # the patched editor ships the stadium finger slot (the build compiled the patched TS)
          grep -rq 'Stadium slot' ${frontend}
          echo "PASS help is side-effect free, version names ${version}, unknown arguments refused, stadium slot shipped" > $out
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
          export PYTHONPATH="${config.packages.toolgrid-py-src}"
          bash ${./../tests/e2e.sh} ${launcher}/bin/tracefinity ${pythonEnv}/bin/python ${./../tests/e2e-tracefinity.py} ${fixture} | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';
  };
}
