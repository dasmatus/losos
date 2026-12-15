# The box both mode tests boot: LosOS Login, lososd, LosOS Chat and the
# mode on, Tor off, its one relay the test's own.
{
  pkgs,
  lososPkgs,
  relay,
  ui,
}:
_: {
  imports = [
    ../../../modules/options.nix
    ../../../modules/containers.nix
    ../../../modules/tls.nix
    ../../../modules/daemon.nix
    ../../../modules/identity.nix
    ../../../modules/credentials.nix
    ../../../modules/chat.nix
    ../../../modules/super-duper-secure-messaging.nix
  ];
  losos = {
    hostName = "mattbox";
    backend.package = lososPkgs.losos-ctl;
    backend.plugins = lososPkgs.losos-plugins;
    admin.ui = ui;
    git.enable = false;
    tpm.enable = false;
    superDuperSecureMessaging = {
      enable = true;
      tor.enable = false;
      smpServers = [ "smp://${relay.fingerprint}@relay:5223" ];
    };
  };
  networking.hostName = "mattbox";
  users.users.notshared = {
    isNormalUser = true;
    uid = 1000;
    group = "notshared";
    homeMode = "700";
  };
  users.groups.notshared.gid = 1000;
  systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];
  environment.systemPackages = [
    pkgs.curl
    pkgs.file
  ];
  virtualisation = {
    memorySize = 3072;
    cores = 2;
    vlans = [ 1 ];
  };
}
