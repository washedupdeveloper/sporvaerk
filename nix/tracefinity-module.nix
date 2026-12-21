# The NixOS module phoenix imports as `inputs.sporvaerk.nixosModules.tracefinity` (M7b).
#
# The launcher comes from the caller (the flake's `packages.<system>.tracefinity`), so the
# module carries no pin of its own. State goes to /var/lib/tracefinity
# (`StateDirectory=tracefinity`), where the launcher seeds the pinned model weights on every
# start; the service counts as started when /health answers through nginx.
{ launcher }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.sporvaerk.tracefinity;

  # `systemctl start` returns when the main process is exec'd, which for the launcher is
  # seconds before uvicorn, Next and nginx serve. Poll the health endpoint through nginx so
  # "active" means the whole chain answers.
  waitForHealth = pkgs.writeShellScript "sporvaerk-tracefinity-wait-health" ''
    export PATH=${
      lib.makeBinPath [
        pkgs.coreutils
        pkgs.curl
      ]
    }
    i=0
    while [ "$i" -lt 240 ]; do
      if curl -fsS --max-time 2 "http://127.0.0.1:${toString cfg.port}/health" >/dev/null 2>&1; then
        exit 0
      fi
      sleep 0.5
      i=$((i + 1))
    done
    echo "sporvaerk-tracefinity: /health did not answer on 127.0.0.1:${toString cfg.port} within 120 s" >&2
    exit 1
  '';
in
{
  options.services.sporvaerk.tracefinity = {
    enable = lib.mkEnableOption "Tracefinity, the sporvaerk photo-to-outline and Gridfinity tool";
    port = lib.mkOption {
      type = lib.types.port;
      default = 3000;
      description = "Loopback port for the UI, API and /health (bound to 127.0.0.1 only).";
    };
    authMode = lib.mkOption {
      type = lib.types.enum [
        "open"
        "native"
      ];
      default = "open";
      description = ''
        Tracefinity's AUTH_MODE. `open` (the default) serves the state without a login: the
        service is bound to loopback and is a single-user tool, so there is no account to
        create and no email to type. `native` restores Tracefinity's login (first-run setup
        creates the admin account). Switching an existing state directory to `open` needs its
        `storage/users.json` and `storage/auth_tokens.json` removed first: Tracefinity refuses
        to start in open mode while native accounts are on disk.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.services.sporvaerk-tracefinity = {
      description = "Tracefinity — photos to traced tool outlines and Gridfinity bins";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      # DynamicUser sets no HOME, and the launcher's default state-dir expression expands
      # $HOME before --data-dir is parsed (`set -u` would stop it at "HOME: unbound variable").
      environment.HOME = "/var/lib/tracefinity";
      environment.AUTH_MODE = cfg.authMode;
      serviceConfig = {
        Type = "exec";
        ExecStart = "${launcher}/bin/tracefinity --data-dir /var/lib/tracefinity --port ${toString cfg.port}";
        ExecStartPost = waitForHealth;

        # The launcher seeds the pinned model weights into this directory on every start
        # (no network at run time) and keeps its JSON store under storage/.
        StateDirectory = "tracefinity";
        StateDirectoryMode = "0750";
        DynamicUser = true;

        Restart = "on-failure";
        RestartSec = 5;
        # The launcher waits up to 120 s for its three ports, then the probe waits 120 s.
        TimeoutStartSec = 300;
        TimeoutStopSec = 45;
      };
    };
  };
}
