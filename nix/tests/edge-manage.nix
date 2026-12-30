# nixos-test-vms config for a local edge gateway managing the box joined to it.
#
# Boots three VMs on two virtual networks:
#   * `edge` — losos.edgeGateway.enable with losos.edgeGateway.lan.advertise and
#              losos.edgeGateway.manage.enable: the registrar serves the manage page
#              and its API (edge/registrar/src/server/manage.rs) under a key
#              it makes on first start. On both networks, routing between.
#   * `far`  — the same edge, on the second network only: as far as the box
#              is concerned, an edge out on the internet.
#   * `box`  — lososd (modules/daemon.nix) with its option document
#              (modules/config-repo.nix), the mDNS the real box runs, and the
#              edge path (modules/proxy.nix): tunnel client, announce, and
#              the loopback-only nginx server the edge's calls land on.
#
# Asserts what backend/edge-core/src/manage.rs, backend/sections.json and
# edge/registrar/src/server/manage/fleet.rs promise (the rebuild a change
# queues has no flake here and fails; overrides.nix is read):
#   1. the box finds the gateway its configuration names on the LAN and
#      joins it, with no switch; the edge makes its key at 0600;
#   2. left, the edge lists the box but relays nothing, a call forged
#      as the tunnel delivers it, with the box's token, is refused by
#      lososd, the box's own administrators set its options again, and it
#      does not go back by itself;
#   3. the manage server on the box takes loopback only: the same call from
#      the LAN is turned away by nginx, and lososd ignores the edge header
#      without the token;
#   4. connected again, the box says so on its next heartbeat;
#   5. through the edge, every option the document marks managed and the
#      apps answer, and nothing else; the owner's routes (options, apply,
#      people, …) are 403;
#   6. a value set on the gateway for all boxes reaches the box, and one set
#      for this box alone wins over it; the box refuses the same options from
#      its own administrator (409); options that stay the box's own are
#      refused from the edge and write nothing;
#   7. a value set while the box was away reaches it once it is back;
#   8. a named admin signs in, and the box lists what they changed;
#   9. the page has its policy;
#  10. an edge outside the box's network may not manage it, even one the box
#      found through an advert on its own LAN, was connected to by its
#      administrator and tunnels through: `far` sits on a second network
#      behind `edge` (which routes), and every call it relays is refused.
{
  pkgs,
  lososPkgs ? import ../packages.nix { inherit pkgs; },
}:

let
  inherit (pkgs) lib;
  proxyTokenValue = "test-proxy-token-0123456789abcdef";
  proxyToken = "/var/secrets/losos-proxy-token";
  secretFiles = {
    systemd.tmpfiles.rules = [
      "d /var/secrets 0700 root root - -"
      "f ${proxyToken} 0600 root root - ${proxyTokenValue}"
    ];
  };
  # The page the edge serves, small: the admin UI's own bundle is
  # tests/manage.browser.ts's business, the routes around it are this one's.
  ui = pkgs.runCommand "losos-manage-ui-fixture" { } ''
    mkdir -p $out/manage $out/assets
    echo '<!doctype html><title>LosOS edge</title>' > $out/manage/index.html
    echo 'void 0' > $out/assets/page-test.js
    echo 'void 0' > $out/theme-boot.js
  '';
  # The test network's /etc/hosts names both machines; mDNS finds the
  # advert, and the records it carries name the edge the same way.
  edgeUrl = "http://edge:8443";
  farUrl = "http://far:8443";
  anEdge =
    name:
    { ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
        secretFiles
      ];
      _module.args.self = {
        packages.x86_64-linux = {
          inherit (lososPkgs) losos-registrar;
          losos-admin-ui = ui;
        };
      };
      networking.hostName = name;
      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.cfd";
        registrarApiPort = 8443;
        tunnelBindPort = 2333;
        tunnelPortRange = "50000-50010";
        reconcileInterval = "2s";
        heartbeatTtl = "30s";
        tenants.office-box = {
          hostname = "office-box.example.test";
          tokenFile = proxyToken;
        };
        manage = {
          enable = true;
          inherit ui;
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };
in

pkgs.testers.nixosTest {
  name = "losos-edge-manage";

  nodes = {
    edge =
      { ... }:
      {
        imports = [ (anEdge "edge") ];
        losos.edgeGateway.lan = {
          advertise = true;
          url = edgeUrl;
          tunnelEndpoint = "edge:2333";
        };
        # The router between the box's network and far's.
        virtualisation.vlans = [
          1
          2
        ];
        boot.kernel.sysctl = {
          "net.ipv4.ip_forward" = 1;
          "net.ipv6.conf.all.forwarding" = 1;
        };
      };

    far =
      { ... }:
      {
        imports = [ (anEdge "far") ];
        # Not advertised (no mDNS crosses a router) but dialable.
        losos.edgeGateway.registrarApiBind = "::";
        virtualisation.vlans = [ 2 ];
        networking.interfaces.eth1 = {
          ipv4.routes = [
            {
              address = "192.168.1.0";
              prefixLength = 24;
              via = "192.168.2.2";
            }
          ];
          ipv6.routes = [
            {
              address = "2001:db8:1::";
              prefixLength = 64;
              via = "2001:db8:2::2";
            }
          ];
        };
      };

    box =
      { ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/daemon.nix
          ../../modules/config-repo.nix
          ../../modules/mdns.nix
          ../../modules/proxy.nix
          secretFiles
        ];
        networking.hostName = "office-box";
        losos = {
          backend.package = lososPkgs.losos-ctl;
          # No LosOS Repos in this VM: the changes are committed nowhere.
          configRepo.enable = false;
          mdns.enable = true;
          edgeGateway = {
            tunnel.enable = true;
            tunnelEndpoint = "edge:2333";
            registrarUrl = edgeUrl;
            hostname = "office-box.example.test";
            applianceId = "office-box";
            tokenFile = proxyToken;
            heartbeatInterval = "3s";
            registrar.package = lososPkgs.losos-registrar;
          };
        };
        # The manage server proxy.nix adds; port 80 open so step 3 can try
        # it from the LAN.
        services.nginx.enable = true;
        networking.firewall.allowedTCPPorts = [ 80 ];
        # far's network is one hop away, through edge.
        networking.interfaces.eth1 = {
          ipv4.routes = [
            {
              address = "192.168.2.0";
              prefixLength = 24;
              via = "192.168.1.2";
            }
          ];
          ipv6.routes = [
            {
              address = "2001:db8:2::";
              prefixLength = 64;
              via = "2001:db8:1::2";
            }
          ];
        };
        environment.systemPackages = [ pkgs.jq ];
        virtualisation = {
          memorySize = 1536;
          cores = 2;
        };
      };
  };

  testScript =
    ''
      TOKEN = "${proxyTokenValue}"
      edge_url = "${edgeUrl}"
      far_url = "${farUrl}"
    ''
    + lib.concatMapStrings (part: builtins.readFile (./edge-manage + "/${part}.py")) [
      "join" "settings" "admins" "outside"
    ];
}
