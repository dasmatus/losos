# A box for login-rqlite.nix whose `older` system runs rqlite as LosOS did
# before it had a password: the same data folder, plain HTTP, no credentials.
# Switching from it to the box's own system is the update an owner gets.
{
  pkgs,
  lososPkgs,
  peer,
}:
{ config, lib, ... }:
let
  data = "/var/lib/losos-login-rqlite";
in
{
  imports = [
    ../../modules/options.nix
    ../../modules/containers.nix
    ../../modules/tls.nix
    ../../modules/daemon.nix
    ../../modules/identity.nix
  ];
  losos = {
    hostName = "box-older";
    backend.package = lososPkgs.losos-ctl;
    admin.ui = lososPkgs.losos-admin-ui;
    git.enable = false;
  };
  systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];

  # What renaming the box changes for rqlite.
  specialisation.renamed.configuration.losos.identity.rqlite.nodeId = "renamed";
  # Clustering switched on later, on a box with sign-in data of its own.
  specialisation.clustered.configuration.losos.identity.rqlite = {
    advertiseAddr = "192.168.1.4";
    join = [ "192.168.1.1:4002" ];
    peerCertificates = [ peer ];
  };
  specialisation.older.configuration = {
    # Its programs had no password to load.
    losos.credentials.entries = {
      rqlite-password.services = lib.mkForce [ ];
      rqlite-tls-key.services = lib.mkForce [ ];
    };
    systemd.services = {
      # Today's LosOS Login does not talk to an open rqlite, so something else
      # answers on its port.
      losos-login.serviceConfig.ExecStart = lib.mkForce "${pkgs.python3}/bin/python3 -m http.server --bind 127.0.0.1 9091";
      losos-login-rqlite = lib.mkForce {
        unitConfig.ConditionPathExists = "/var/lib/losos-identity/users.yml";
        serviceConfig = {
          User = "losos-login";
          Group = "losos-login";
          StateDirectory = "losos-login-rqlite";
          StateDirectoryMode = "0700";
          ExecStart = "${pkgs.rqlite}/bin/rqlited -node-id ${config.losos.identity.rqlite.nodeId} -http-addr 127.0.0.1:4001 -raft-addr 127.0.0.1:4002 ${data}";
          Restart = "always";
          RestartSec = "2s";
        };
      };
    };
  };
  virtualisation = {
    memorySize = 1536;
    cores = 2;
    vlans = [ 1 ];
  };
}
