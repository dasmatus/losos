# OpenCode in its own container, for one thing: finding out why an app or a
# Store service does not start and how it should be set up
# (backend/src/repair/). lososd decides what it is told and what of its
# answer is done; the container gets a question on its input and writes an
# answer to its output.
#
# It has no part of the box: a file system of its own from the Nix store,
# read-only, memory for its home, no capabilities, a user nothing else has,
# and a firewall that lets it reach https on the internet and nothing
# nearer. Nothing of it is on a box that has repairs or AI off.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.repair;
  on = cfg.enable && !config.losos.ai.disable && config.losos.backend.package != null;
  dir = "/run/losos-repair";
  uid = toString (import ./repair/uid.nix);
  root = import ./repair/root.nix {
    inherit pkgs lib;
    inherit (config.lososInternal.repair) authority;
  };
  firewall = import ./repair/firewall.nix { inherit pkgs; };
  environment = {
    HOME = "/home";
    LD_LIBRARY_PATH = "/lib64";
    # A folder it cannot write, or it would fetch parts of itself there.
    XDG_CONFIG_HOME = "/etc/config";
    SSL_CERT_FILE = "/etc/ssl/ca.crt";
    NODE_EXTRA_CA_CERTS = "/etc/ssl/ca.crt";
    OPENCODE_CONFIG = "/etc/opencode/opencode.json";
    OPENCODE_DISABLE_AUTOUPDATE = "1";
    OPENCODE_DISABLE_DEFAULT_PLUGINS = "1";
    OPENCODE_DISABLE_LSP_DOWNLOAD = "1";
    OPENCODE_DISABLE_MODELS_FETCH = "1";
    OPENCODE_DISABLE_PROJECT_CONFIG = "1";
    OPENCODE_ENABLE_EXA = "1";
  };
  run = [
    "${config.virtualisation.podman.package}/bin/podman"
    "--root=${dir}-podman/root"
    "--runroot=${dir}-podman/run"
    "--storage-driver=vfs"
    "--cgroup-manager=cgroupfs"
    "--events-backend=none"
    "run"
    "--rm"
    "--interactive"
    "--name=losos-repair"
    "--replace"
    "--pull=never"
    # The unit's own limits below hold for it.
    "--cgroups=disabled"
    "--network=host"
    "--dns=none"
    "--no-hosts"
    "--no-hostname"
    "--user=${uid}:${uid}"
    "--cap-drop=all"
    "--security-opt=no-new-privileges"
    "--read-only"
    "--read-only-tmpfs=false"
    "--tmpfs=/home:rw,exec,nosuid,nodev,size=256m,mode=0700,uid=${uid},gid=${uid}"
    "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=256m,mode=0700,uid=${uid},gid=${uid}"
    "--workdir=/tmp"
    "--log-driver=none"
  ]
  ++ lib.optional (
    config.losos.docker.enable && config.lososInternal.apparmor
  ) "--security-opt=apparmor=losos-container"
  ++ lib.mapAttrsToList (name: value: "--env=${name}=${value}") environment
  ++ [
    "--rootfs"
    "${root}"
    "/bin/opencode"
    "run"
    "--format=json"
    "--print-logs"
    "--log-level=ERROR"
    "--model=\${MODEL}"
  ];
in
{
  config = lib.mkMerge [
    {
      systemd.services.lososd.environment.LOSOS_REPAIR_AUTOMATIC =
        if on && cfg.automatic then "1" else "0";
    }
    (lib.mkIf on {
      # Changes an app's Compose file without losing its comments.
      systemd.services.lososd.path = [ pkgs.yq-go ];
      systemd.tmpfiles.rules = [ "d ${dir} 0700 root root -" ];

      users.users.losos-repair = {
        isSystemUser = true;
        uid = import ./repair/uid.nix;
        group = "losos-repair";
      };
      users.groups.losos-repair.gid = import ./repair/uid.nix;

      systemd.services.losos-repair = {
        description = "OpenCode looking for what is wrong with one service";
        after = [ "network-online.target" ];
        wants = [ "network-online.target" ];
        # Podman takes AppArmor for turned off when it cannot find this.
        path = [ pkgs.apparmor-parser ];
        restartIfChanged = false;
        # lososd asks one model after another.
        startLimitIntervalSec = 0;
        serviceConfig = {
          Type = "oneshot";
          EnvironmentFile = "${dir}/model";
          StandardInput = "file:${dir}/prompt";
          StandardOutput = "truncate:${dir}/answer";
          StandardError = "journal";
          ExecStartPre = "${pkgs.nftables}/bin/nft -f ${firewall}";
          ExecStart = lib.concatStringsSep " " run;
          # 1 is a model that gave no answer, 75 a limit (repair/limit.ts).
          # Podman's own errors stay failures, which Settings shows.
          SuccessExitStatus = [
            1
            75
          ];
          TimeoutStartSec = 600;
          # It does not listen to a polite stop.
          KillSignal = "SIGKILL";
          MemoryMax = "1G";
          MemorySwapMax = "0";
          TasksMax = 128;
          CPUWeight = "idle";
          IOSchedulingClass = "idle";
          # The firewall again, by another part of the kernel.
          IPAddressAllow = [ "127.0.0.53" ];
          IPAddressDeny = [
            "localhost"
            "link-local"
            "multicast"
            "10.0.0.0/8"
            "100.64.0.0/10"
            "172.16.0.0/12"
            "192.168.0.0/16"
            "::/0"
          ];
        };
      };
    })
  ];
}
