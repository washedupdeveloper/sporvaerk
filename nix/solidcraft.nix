{
  pkgs,
  config,
  root,
  ...
}:
# SolidCraft v0.68.0 (MIT OR Apache-2.0): the official CLI-only release tarball as a
# fixed-output derivation, checksum pinned (it matches upstream's v0.68.0 SHA256SUMS.txt).
#
# The tagged upstream flake (`github:tangency-labs/solidcraft/v0.68.0`, rev 97d97b0) is the
# reference for what this release is, but its `rustPlatform.buildRustPackage` cannot be built
# on this machine: the app+CLI build was OOM-killed by the kernel at 12.8 GiB RSS of a single
# rustc, and the CLI-only crate with CARGO_BUILD_JOBS=4 brought the 16 GB WSL guest to a
# standstill (measured; see the m5-solidcraft-cli change design.md). The release tarball is
# the same tag's artifact, built by upstream CI.
#
# The CLI is the whole headless surface: `run`, `exec`, `eval`, `snapshot`, `render`,
# `export`, `commands`, `skill`, `mcp`. MCP is built in: `solidcraft-cli mcp --headless`
# speaks JSON-RPC 2.0 on stdio. Telemetry and the update check are switched off in the
# wrapper so a sandboxed run never waits on a connection it cannot make.
let
  version = "0.68.0";

  src = pkgs.fetchurl {
    url = "https://github.com/tangency-labs/solidcraft/releases/download/v${version}/solidcraft-cli-${version}-linux-x86_64.tar.gz";
    hash = "sha256-hO2P0qa+N7UindVMjOMKNnWaZ1Ltb0lllKmcUv4nBWw=";
  };

  solidcraft-cli = pkgs.stdenv.mkDerivation {
    pname = "solidcraft-cli";
    inherit version src;

    # The binary links only libc, libm and libgcc_s (measured with ldd); autoPatchelf fixes
    # the ELF interpreter and sets the rpath to the nixpkgs glibc/libgcc.
    nativeBuildInputs = [
      pkgs.autoPatchelfHook
      pkgs.makeWrapper
    ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib ];
    strictDeps = true;

    sourceRoot = "solidcraft-cli-${version}-linux-x86_64";

    installPhase = ''
      runHook preInstall
      install -Dm755 solidcraft-cli $out/bin/solidcraft-cli
      install -d $out/share/doc/solidcraft-cli
      install -m644 LICENSE-MIT LICENSE-APACHE README.md NOTICE THIRD-PARTY-LICENSES.txt \
        $out/share/doc/solidcraft-cli/
      runHook postInstall
    '';

    postFixup = ''
      wrapProgram $out/bin/solidcraft-cli \
        --set DO_NOT_TRACK 1 \
        --set SOLIDCRAFT_NO_TELEMETRY 1 \
        --set SOLIDCRAFT_UPDATE_CHECK 0
    '';

    meta = {
      description = "SolidCraft CLI: headless parametric CAD and its built-in MCP server";
      homepage = "https://solidcraft.io";
      license = with pkgs.lib.licenses; [
        mit
        asl20
      ];
      mainProgram = "solidcraft-cli";
      platforms = [ "x86_64-linux" ];
      sourceProvenance = [ pkgs.lib.sourceTypes.binaryNativeCode ];
    };
  };
in
{
  packages.solidcraft-cli = solidcraft-cli;

  apps.solidcraft-cli = {
    type = "app";
    program = "${solidcraft-cli}/bin/solidcraft-cli";
    meta.description = "SolidCraft ${version} CLI (headless; `solidcraft-cli mcp --headless` is the MCP server)";
  };

  # The CLI reports its version, and its MCP server completes the stdio handshake and lists
  # its default tool set. Run in the sandbox: no network, no display.
  checks = {
    solidcraft-mcp =
      pkgs.runCommand "solidcraft-mcp"
        {
          nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
        }
        ''
          export HOME=$TMPDIR
          test "$(${solidcraft-cli}/bin/solidcraft-cli --version)" = "solidcraft-cli ${version}"
          grep -q "SOLIDCRAFT_NO_TELEMETRY" ${solidcraft-cli}/bin/solidcraft-cli
          grep -q "SOLIDCRAFT_UPDATE_CHECK" ${solidcraft-cli}/bin/solidcraft-cli
          python3 ${./../tests/solidcraft_probe.py} ${solidcraft-cli}/bin/solidcraft-cli | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';

    # The headless proof: examples/shadowbox.json builds a parametric shadowbox from drawer
    # parameters, exports STL, and trimesh checks the mesh (watertight, bbox = parameters,
    # analytic volume; a second --param run).
    unit-solidcraft-shadowbox =
      pkgs.runCommand "unit-solidcraft-shadowbox"
        {
          nativeBuildInputs = [
            config.packages.sporvaerk-dev-python
            solidcraft-cli
          ];
          SOLIDCRAFT_CLI = "${solidcraft-cli}/bin/solidcraft-cli";
        }
        ''
          cp -r ${root}/tests tests
          cp -r ${root}/examples examples
          chmod -R u+w tests examples
          export HOME=$TMPDIR
          pytest -q -p no:cacheprovider tests/test_solidcraft_shadowbox.py | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';

    # The keyed-endpoint workaround for bench-assistant: scripts/auth-proxy.py adds the bearer
    # key to loopback-forwarded OpenAI-compatible requests and streams SSE. A stub upstream on
    # 127.0.0.1 checks the injected header; no real key is involved.
    unit-auth-proxy =
      pkgs.runCommand "unit-auth-proxy"
        {
          nativeBuildInputs = [ config.packages.sporvaerk-dev-python ];
        }
        ''
          cp -r ${root}/scripts scripts
          cp -r ${root}/tests tests
          chmod -R u+w scripts tests
          export HOME=$TMPDIR
          pytest -q -p no:cacheprovider tests/test_auth_proxy.py | tee $out
          test ''${PIPESTATUS[0]} -eq 0
        '';
  };
}
