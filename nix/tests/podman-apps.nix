# nixos-test-vms config for apps that run as `notshared` on rootless Podman
# quadlets (modules/apps/, backend/src/compose.rs).
#
# The box runs lososd, the app job and nginx, and no cluster at all: neither
# LosOS Cloud nor LosOS Repos runs here, so k3s is not even in the system. The
# laptop is the computer on the LAN that opens the apps. Nothing comes from a registry:
# one small image, built here, is loaded from the store by the box's own
# app and used by every app after it. The test checks:
#
#   1. one of the box's own apps (losos.apps.builtin) starts at boot from
#      its Compose file and serves its page on its path of the front door;
#   2. GET /api/apps offers installs with no cluster, and the Helm
#      catalogue and chart routes are gone;
#   3. an app in the LosOS app format, sent to POST /api/apps/compose with
#      its files, runs: its page on its LAN port, its two services talking
#      by name, its data written as notshared (uid 1000) into
#      /home/notshared/data/apps/<name>, its processes notshared on the host;
#   4. an app that asks for privileges is refused with the reason, before
#      anything starts;
#   5. a second app runs beside the first, each service a quadlet unit of
#      its own run as notshared;
#   6. nothing an app runs can reach lososd's API;
#   7. after a reboot every app is back, data and all;
#   8. every installed notshared app's Compose file is in notshared's own
#      Git repo, a commit per install, and nowhere a refused app's;
#   9. removing an app stops it and closes its port, its data stays, and
#      its folder leaves the repo in a commit of its own;
#  10. Traefik, not nginx, holds the apps' LAN ports: it routes each one by
#      the labels the shaping wrote on the app's containers, turns away the
#      box itself as the LAN guard does, and an app's port opens and closes
#      with its containers, with no nginx file and no reload;
#  11. GET /api/statistics (lososd's statistics plugin) counts what the
#      laptop asked for, per app and per minute, and the Overview's
#      Statistics tile opens Settings › Statistics.
#
# The front door is the real one (modules/containers.nix) with the real
# admin UI, so `bun nix/demo/record-driver.ts losos-podman-apps` photographs the Apps
# pane and the apps' pages at each step (nix/demo/recorder.py).
#
# Slow without KVM: rootless Podman under TCG takes a while per container.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  # busybox's httpd and sh are all the apps below need.
  image = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-hello";
    tag = "1";
    contents = [ pkgs.busybox ];
  };

  builtinSite = pkgs.writeTextDir "site/index.html" "hello from the box's own app\n";

  # An app in the LosOS app format, as the AI builder or an owner sends it.
  notes = builtins.toJSON {
    release = "notes";
    title = "Notes";
    compose = ''
      x-losos:
        port: 8097
      services:
        web:
          image: localhost/losos-hello:1
          command: ["httpd", "-f", "-p", "8097", "-h", "/site"]
          ports: ["8097"]
          volumes:
            - ./site:/site:ro
        writer:
          image: localhost/losos-hello:1
          command:
            - sh
            - -c
            - |
              id -u > /data/uid
              until wget -qO /data/from-web http://web:8097/; do sleep 1; done
              exec sleep 100000
          volumes:
            - data:/data
          depends_on: [web]
      volumes:
        data: {}
    '';
    files = {
      "site/index.html" = "notes from an app the owner sent\n";
    };
  };

  greedy = builtins.toJSON {
    release = "greedy";
    compose = ''
      services:
        web:
          image: localhost/losos-hello:1
          privileged: true
    '';
  };

  hello = builtins.toJSON {
    release = "hello";
    title = "Hello";
    compose = ''
      x-losos:
        port: 8096
      services:
        web:
          image: localhost/losos-hello:1
          command: ["httpd", "-f", "-p", "8096", "-h", "/site"]
          volumes:
            - ./site:/site:ro
    '';
    files = {
      "site/index.html" = "hello from a second app\n";
      "site/word" = "swordfish\n";
    };
  };

  bodies = pkgs.runCommand "app-bodies" { } ''
    mkdir -p $out
    cp ${pkgs.writeText "notes.json" notes} $out/notes.json
    cp ${pkgs.writeText "greedy.json" greedy} $out/greedy.json
    cp ${pkgs.writeText "hello.json" hello} $out/hello.json
  '';
in

pkgs.testers.nixosTest {
  name = "losos-podman-apps";

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/apps
        ../../modules/containers.nix
      ];
      losos = {
        backend.package = lososPkgs.losos-ctl;
        # GET /api/statistics is a plugin (backend/plugins/statistics).
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = lososPkgs.losos-admin-ui;
        # The spare key signs in; LosOS Login has a test of its own.
        identity.enable = false;
        # No modules/cluster.nix: no cluster on this box.
        git.enable = false;
        apps.builtin.welcome = {
          compose = {
            "x-losos" = {
              port = 8091;
              images = [ "${image}" ];
            };
            services.web = {
              image = "localhost/losos-hello:1";
              command = [
                "httpd"
                "-f"
                "-p"
                "8091"
                "-h"
                "/site"
              ];
              volumes = [ "./site:/site:ro" ];
            };
          };
          files = builtinSite;
          path = "/welcome/";
        };
      };

      # What modules/configuration.nix gives the real box.
      users.groups.notshared.gid = 1000;
      users.users.notshared = {
        uid = 1000;
        isNormalUser = true;
        group = "notshared";
        homeMode = "700";
      };
      systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];

      environment.systemPackages = [ pkgs.jq ];

      virtualisation = {
        memorySize = 3072;
        cores = 2;
        diskSize = 4096;
      };
    };

    laptop = _: { };
  };

  testScript =
    builtins.readFile ../demo/recorder.py
    + ''
      BODIES = "${bodies}"
      GIT = "${pkgs.gitMinimal}/bin/git"
    ''
    + builtins.readFile ./podman-apps-install.py
    + builtins.readFile ./podman-apps-after.py;
}
