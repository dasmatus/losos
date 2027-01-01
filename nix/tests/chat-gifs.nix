# GIFs in LosOS Chat on a booted box (modules/chat-gifs.nix,
# admin-ui/app/src/chat/gifs/), and the pull request's pictures of them.
#
# The box runs LosOS Login, lososd, nginx and Synapse as they ship, with
# GIPHY and Tenor on; `web` stands in for GIPHY and Tenor under their real
# names (chat-gifs/web.nix) and carries the browser's traffic. The browser
# is Chromium in the test driver (nix/tests/screens/capture.ts). It checks:
#
#   * lososd hands the chat page the key, the rating and Tenor's switch,
#     and nothing while both are off (the specialisation `gifsOff`) or
#     GIPHY is on without a key (`noKey`), which still builds;
#   * Settings > Features names the key GIPHY's switch waits for;
#   * the chat page's policy lets in GIPHY's API and pictures and Tenor's
#     frame only while they are on;
#   * the GIF button, GIPHY's attribution and its terms behind the salmon
#     tooltip, a GIF sent and drawn, the Tenor tab, and a pasted Tenor link
#     drawn in Tenor's frame, under the page's cross-origin isolation.
#
#   nix build .#checks.x86_64-linux.losos-chat-gifs   # result/{before,after}/
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  ui = import ./ui-without-lab.nix { inherit pkgs lososPkgs; };
in
pkgs.testers.nixosTest {
  name = "losos-chat-gifs";
  globalTimeout = 2 * 3600;

  nodes = {
    web = import ./chat-gifs/web.nix { inherit pkgs; };
    box =
      { lib, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/containers.nix
          ../../modules/tls.nix
          ../../modules/daemon.nix
          ../../modules/identity.nix
          ../../modules/credentials.nix
          ../../modules/chat.nix
          ../../modules/config-repo.nix
        ];
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          git.enable = false;
          tpm.enable = false;
          chat.gifs = {
            giphy = {
              enable = true;
              key = "standInKey0123";
              rating = "pg";
            };
            tenor.enable = true;
          };
        };
        # The same box as main ships it: no GIFs at all.
        specialisation.gifsOff.configuration.losos.chat.gifs = {
          giphy.key = lib.mkForce "";
          giphy.enable = lib.mkForce false;
          tenor.enable = lib.mkForce false;
        };
        # GIPHY on with its key left empty, as the switch alone leaves it.
        specialisation.noKey.configuration.losos.chat.gifs = {
          giphy.key = lib.mkForce "";
          tenor.enable = lib.mkForce false;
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
        environment.systemPackages = [ pkgs.curl ];
        virtualisation = {
          memorySize = 3072;
          cores = 2;
          vlans = [ 1 ];
        };
      };
  };

  testScript = ''
    CAPTURE = "${screens.capture}/bin/losos-capture"
  ''
  + builtins.readFile ./chat-gifs/script.py;
}
