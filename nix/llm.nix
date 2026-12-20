{
  pkgs,
  ...
}:
# `llm-check` — the local LLM endpoint probe (M6, Route B): prints what answers on
# /v1/models and the env lines the two consumers need. The server itself is llama.cpp's
# Windows Vulkan build on the host (see docs/usage-llm.md); this flake carries the client
# side only.
let
  llm-check = pkgs.writeShellApplication {
    name = "llm-check";
    runtimeInputs = [
      pkgs.curl
      pkgs.jq
    ];
    text = ''
      url="''${1:-http://127.0.0.1:8090}"
      url="''${url%/}"
      tmp="$(mktemp)"
      trap 'rm -f "$tmp"' EXIT
      echo "LLM endpoint: $url"
      code="$(curl -s -m 10 -o "$tmp" -w "%{http_code}" "$url/v1/models" || true)"
      echo "GET $url/v1/models -> ''${code:-000}"
      if [ "''${code:-000}" != "200" ]; then
        echo "no endpoint on $url — is llama-server running? (docs/usage-llm.md)" >&2
        exit 1
      fi
      id="$(jq -r '.data[0].id // empty' "$tmp")"
      echo "model: $id"
      jq -r '.data[] | "  " + .id + "  " + ((.architecture.input_modalities // []) | join(","))' "$tmp" || true
      echo "Tracefinity naming:"
      echo "  export TOOL_LABEL_PROVIDER=openrouter"
      echo "  export OPENROUTER_API_KEY=local-key-not-needed"
      echo "  export OPENROUTER_URL=$url/v1/chat/completions"
      echo "  export OPENROUTER_LABEL_MODEL=$id"
      echo "SolidCraft: endpoint $url/v1 model $id"
    '';
  };
in
{
  packages.llm-check = llm-check;

  apps.llm-check = {
    type = "app";
    program = "${llm-check}/bin/llm-check";
    meta.description = "Probe the local LLM endpoint (/v1/models) and print the consumer env lines";
  };

  # No endpoint in the sandbox: the probe must fail fast with its message, not hang.
  checks.llm-check-offline =
    pkgs.runCommand "llm-check-offline"
      {
        nativeBuildInputs = [ llm-check ];
      }
      ''
        if llm-check http://127.0.0.1:1 > $out 2>&1; then
          echo "llm-check should have failed without an endpoint" >&2
          exit 1
        fi
        grep -q "GET http://127.0.0.1:1/v1/models -> 000" $out
        grep -q "no endpoint on http://127.0.0.1:1" $out
      '';
}
