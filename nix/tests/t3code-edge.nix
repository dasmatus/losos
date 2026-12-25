# T3 Code hosted on an edge (modules/edge-t3code.nix) with its agents on two
# boxes: the real T3 server, shims, door, tunnel and workers. Only the
# sign-in and the agent are stand-ins (t3code-edge/{t3,box}.nix).
#
# `edge` hosts it, `den` and `attic` are its boxes and `internet` is one
# public address, 9.9.9.9, and a cloud's metadata address as well. The test
# (t3code-edge/test.py) checks:
#
#   1. a box gets the sign-in code from `POST /t3code`, it is not in the
#      edge's journal, and it is gone once somebody used it;
#   2. T3's own server answers on T3's loopback, and nowhere on the edge;
#   3. a new agent starts on the less busy box, and what it wrote there is
#      on the edge before it has ended;
#   4. when that box loses its power, its agent ends with words, and the
#      next one starts on the other box;
#   5. a program with T3's rights reaches the internet and the door, and
#      each thing it must not reach is refused by itself: files, sockets,
#      the edge's loopback and addresses, the tunnels, the LAN, the metadata
#      address, other processes, and more rights.
{ pkgs }:
let
  packages = import ../packages.nix { inherit pkgs; };
  internet = "9.9.9.9";
  metadata = "169.254.169.254";

  tokens = {
    den = "den-token-0123456789abcdef0123456789abcd";
    attic = "attic-token-0123456789abcdef0123456789";
  };
  tokenFile = id: "/var/secrets/${id}";
  secrets = {
    systemd.tmpfiles.rules = [
      "d /var/secrets 0700 root root - -"
    ]
    ++ pkgs.lib.mapAttrsToList (id: token: "f ${tokenFile id} 0600 root root - ${token}") tokens;
  };
  box = id: {
    imports = [
      secrets
      (import ./t3code-edge/box.nix {
        inherit id packages;
        tokenFile = tokenFile id;
      })
    ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-t3code-edge";
  globalTimeout = 3600;

  nodes = {
    internet = {
      networking.interfaces.eth1.ipv4.addresses =
        map
          (address: {
            inherit address;
            prefixLength = 32;
          })
          [
            internet
            metadata
          ];
      networking.firewall.enable = false;
      # /srv/approved is the person who typed the code in.
      services.nginx = {
        enable = true;
        virtualHosts.default = {
          locations."/".return = "200 internet";
          locations."= /approved".root = "/srv";
        };
      };
      virtualisation.memorySize = 512;
    };

    edge =
      { nodes, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/edge.nix
          secrets
        ];
        _module.args.self.packages.x86_64-linux = {
          inherit (packages) losos-registrar losos-t3-shim;
        };
        networking.interfaces.eth1.ipv4.routes =
          map
            (address: {
              inherit address;
              prefixLength = 32;
              via = nodes.internet.networking.primaryIPAddress;
            })
            [
              internet
              metadata
            ];
        networking.firewall.allowedTCPPorts = [ 8443 ];
        losos.edgeGateway = {
          enable = true;
          acmeEmail = "test@losos.cfd";
          registrarApiBind = "::";
          registrarApiPort = 8443;
          tunnelBindPort = 2333;
          tunnelPortRange = "50000-50010";
          reconcileInterval = "2s";
          tenants = pkgs.lib.mapAttrs (id: _: {
            hostname = "${id}.losos.cfd";
            tokenFile = tokenFile id;
          }) tokens;
          t3code = {
            enable = true;
            boxes = [
              "den"
              "attic"
            ];
          };
        };
        lososInternal.edgeT3code.package = import ./t3code-edge/t3.nix { inherit pkgs internet; };
        environment.systemPackages = [ pkgs.jq ];
        virtualisation = {
          memorySize = 2560;
          cores = 2;
        };
      };

    den = box "den";
    attic = box "attic";
  };

  testScript = builtins.readFile ./t3code-edge/test.py;
}
