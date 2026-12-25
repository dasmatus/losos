# A box of ../t3code-edge.nix: the tunnel and the heartbeat of a real one,
# and the worker of its T3 Code machine right on the node, with what the
# machine's unit gives it (modules/t3code/worker.nix). No machine in the
# machine: ../t3code.nix has that.
#
# `codex` stands in for the agent. `codex write FILE` puts what it hears in
# a file of the project, `codex stay` runs until somebody ends it.
{
  id,
  tokenFile,
  packages,
}:
{ pkgs, lib, ... }:
let
  codex = pkgs.writeShellScriptBin "codex" ''
    case "$1" in
      write)
        cat >"$2"
        echo "written on ${id}"
        ;;
      stay)
        echo "staying on ${id}"
        exec sleep infinity
        ;;
      *)
        exit 64
        ;;
    esac
  '';
in
{
  imports = [
    ../../../modules/options.nix
    ../../../modules/proxy.nix
    ../../../modules/credentials.nix
  ];
  losos = {
    hostName = id;
    tpm.enable = false;
    edgeGateway = {
      tunnel.enable = true;
      tunnelEndpoint = "edge:2333";
      registrarUrl = "http://edge:8443";
      hostname = "${id}.losos.cfd";
      applianceId = id;
      inherit tokenFile;
      heartbeatInterval = "3s";
      registrar.package = packages.losos-registrar;
    };
  };
  lososInternal.tunnelServices.t3code = 22350;

  networking.hostName = id;
  # What the edge's T3 Code must not reach.
  networking.firewall.allowedTCPPorts = [ 80 ];
  services.nginx = {
    enable = true;
    virtualHosts.default.locations."/".return = "200 ${id}";
  };

  users.groups.coder.gid = 1000;
  users.users.coder = {
    isNormalUser = true;
    uid = 1000;
    group = "coder";
  };
  systemd.services.worker = {
    wantedBy = [ "multi-user.target" ];
    path = [
      codex
      pkgs.bash
    ];
    environment = {
      LOSOS_T3_USER = "1000:1000";
      LOSOS_T3_HOME = "/home/coder";
      LOSOS_T3_SECRET_FILE = "/run/worker/secret";
      LOSOS_T3_LISTEN = "127.0.0.1:22350";
      HOME = lib.mkForce "/home/coder";
    };
    preStart = ''
      umask 077
      ${packages.losos-registrar}/bin/losos-registrar t3code-secret \
        --token-file ${tokenFile} >/run/worker/secret
    '';
    serviceConfig = {
      RuntimeDirectory = "worker";
      RuntimeDirectoryMode = "0700";
      WorkingDirectory = "/home/coder";
      NoNewPrivileges = true;
      Restart = "always";
      ExecStart = "${packages.losos-t3-worker}/bin/losos-t3-worker";
    };
  };
  environment.systemPackages = [
    pkgs.curl
    pkgs.jq
  ];
  virtualisation = {
    memorySize = 768;
    cores = 1;
  };
}
