# nixos-test-vms config for the card a person's name or picture opens
# (admin-ui/app/src/people/, backend/src/http/together.rs).
#
# The box runs LosOS Login, lososd, nginx, LosOS Cloud, Chat, Mail and Forum
# as they ship. Eva has a profile, a direct chat and a room with Matus, a
# message in his inbox and one in his bin, and a topic on the Forum. Then
#
#   * what the two share is answered for the one who asks: the rooms both
#     are in and no other, the mail outside the bin, and what Eva wrote
#     where everyone may read it;
#   * a browser on the LAN, signed in as Matus, presses Eva's name in Chat,
#     Mail and Settings and sees the card, on a desktop and a phone, with
#     nothing refused by the page's policy;
#   * one press puts Eva in Matus's address book, with her mail address,
#     her chat address and her picture.
#
# With `beforeUi` (the admin pages from before this, built by the caller)
# the specialisation `before` serves them on the same box and data, for the
# pull request's "before" pictures; the flake's check leaves it out.
{
  pkgs,
  beforeUi ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  noLab = import ./admin-ui-without-lab.nix;
  screens = import ./screens { inherit pkgs; };
  # The same browser with an emoji font, for the accolades.
  capture = pkgs.writeShellScriptBin "losos-capture" (
    builtins.replaceStrings
      [ "${import ./fonts.nix { inherit pkgs; }}" ]
      [
        "${
          import ./fonts.nix {
            inherit pkgs;
            extra = [ pkgs.noto-fonts-color-emoji ];
          }
        }"
      ]
      screens.capture.text
  );
  pictures = import ./profile-pictures.nix { inherit pkgs; };
  gateDir = "/run/losos-test-gate";
in
pkgs.testers.nixosTest {
  name = "losos-person-card";
  globalTimeout = 3 * 3600;

  nodes = {
    box = _: {
      imports = [ ./patient.nix ] ++ map (module: ../../modules/${module}.nix) [
        "options"
        "containers"
        "tls"
        "daemon"
        "identity"
        "chat"
        "super-duper-secure-messaging"
        "mail"
        "cloud"
        "forum"
      ];
      networking.hostName = "mattbox";
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = noLab lososPkgs.losos-admin-ui;
        git.enable = false;
        cloud.enable = true;
        # The shared side of the box, where Mail is.
        sharingMyStorage = true;
        cluster.enable = true;
        shared.fscrypt.enable = false;
      };
      # An edge in reach, as far as the Forum can tell, so it takes posts.
      lososInternal.forum = { inherit gateDir; };
      specialisation = lib.optionalAttrs (beforeUi != null) {
        before.configuration.losos.admin.ui = lib.mkForce (noLab beforeUi);
      };
      users = {
        users.shared = {
          isNormalUser = true;
          uid = 1001;
          group = "shared";
          homeMode = "700";
        };
        users.notshared = {
          isNormalUser = true;
          uid = 1000;
          group = "notshared";
          homeMode = "700";
        };
        groups.shared.gid = 1001;
        groups.notshared.gid = 1000;
      };
      systemd.tmpfiles.rules = [
        "d /home/shared/data 0700 shared shared -"
        "d /home/notshared/data 0700 notshared notshared -"
      ];
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 3584;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    # A computer on the LAN. The browser runs in the test driver and reaches
    # the box through this machine's SOCKS proxy, as in nix/tests/home.nix.
    laptop =
      { nodes, ... }:
      {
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
        environment.etc."losos-test/pictures".source = pictures;
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = builtins.readFile ./patient-boot.py + ''
    BEFORE = ${if beforeUi == null then "False" else "True"}
    CAPTURE = "${capture}/bin/losos-capture"
    GATE = "${gateDir}"
  ''
  + builtins.readFile ./person-card/box.py
  + builtins.readFile ./graph/ask.py
  + builtins.readFile ./graph/contacts.py
  + builtins.readFile ./person-card/card.py;
}
