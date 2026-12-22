# nixos-test-vms config for the Overview as a person's home
# (admin-ui/app/src/home/, screens/Home.tsx, backend/plugins/basic/src/desk.rs).
#
# The box runs LosOS Login, lososd, nginx, LosOS Cloud, LosOS Repos and
# Synapse as they ship. Matus has three files in LosOS Cloud, two
# repositories (one with a pull request open, one without), and two issues
# on a board given to him; Eva is the other person on the box. A laptop on
# the LAN signs in as Matus and photographs the Overview (light and dark,
# desktop and phone, and without JavaScript), then writes Eva a quick
# message from it, which LosOS Chat sends end-to-end encrypted: Eva is
# invited to the direct chat and holds only ciphertext from Matus.
#
# With `beforeUi` (the admin pages from before this, built by the caller)
# the specialisation `before` serves them on the same box and data, for the
# pull request's "before" pictures; the flake's check leaves it out.
{
  pkgs,
  beforeUi ? null,
  # Another test on the same box and people: its name, its script and the
  # plans that script names (nix/tests/search-actions.nix).
  name ? "losos-home",
  script ? ./home.py,
  plans ? import ./home-plans.nix { inherit pkgs; },
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  noLab = import ./admin-ui-without-lab.nix;
  screens = import ./screens { inherit pkgs; };
  # Under TCG udev can take past systemd's 90 seconds for the console the
  # test shell needs, and Synapse past five minutes to start (appliance-vm.nix).
  patient.systemd.settings.Manager = {
    DefaultDeviceTimeoutSec = lib.mkForce 1200;
    DefaultTimeoutStartSec = lib.mkForce 1800;
  };
in
pkgs.testers.nixosTest {
  inherit name;
  globalTimeout = 3 * 3600;

  nodes = {
    box = _: {
      imports = [
        patient
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/chat.nix
        ../../modules/cloud.nix
        ../../modules/repos.nix
      ];
      networking.hostName = "mattbox";
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = noLab lososPkgs.losos-admin-ui;
        git.enable = true;
        cloud.enable = true;
      };
      specialisation = lib.optionalAttrs (beforeUi != null) {
        before.configuration.losos.admin.ui = lib.mkForce (noLab beforeUi);
      };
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
        pkgs.jq
        pkgs.gitMinimal
      ];
      virtualisation = {
        memorySize = 3072;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    # A computer on the LAN. The browser runs in the test driver, where
    # Chat's crypto is not slowed down by TCG, and reaches the box through
    # this machine's SOCKS proxy, which resolves names here.
    laptop = { nodes, ... }: {
      imports = [ patient ];
      networking.extraHosts = "${nodes.box.networking.primaryIPAddress} mattbox.local";
      systemd.services.socks = {
        wantedBy = [ "multi-user.target" ];
        after = [ "network-online.target" ];
        wants = [ "network-online.target" ];
        serviceConfig = {
          ExecStart = "${pkgs.microsocks}/bin/microsocks -i 0.0.0.0 -p 1080";
          DynamicUser = true;
        };
      };
      networking.firewall.allowedTCPPorts = [ 1080 ];
      virtualisation.forwardPorts = [
        {
          from = "host";
          host.port = 1080;
          guest.port = 1080;
        }
      ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      virtualisation.vlans = [ 1 ];
      virtualisation.cores = 2;
    };
  };

  testScript =
    let
      values = plans // {
        inherit (screens) capture;
        before = if beforeUi == null then "False" else "True";
      };
    in
    builtins.replaceStrings (map (key: "@${key}@") (builtins.attrNames values)) (map toString (
      builtins.attrValues values
    )) (builtins.readFile ./home-seed.py + builtins.readFile script);
}
