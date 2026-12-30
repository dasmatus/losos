# The edge's sign-in address (edge/registrar/src/sign_in.rs,
# modules/edge-sign-in.nix, modules/proxy.nix).
#
#   * `edge`: the registrar, Traefik and the tunnel, two tenants;
#   * `den`: has the accounts anna and carl (carl is turned off);
#   * `attic`: has anna and boris;
#   * `visitor`: a computer on the network.
#
# 1. Both boxes tell the edge their accounts, and no name crosses the wire in
#    the clear.
# 2. A name leads to a box that has it, by its `.local` name on this network
#    and by its public name through Traefik; the same box every time.
# 3. That box goes away: the name leads to the other box that has it.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  tokenFile = name: "/var/secrets/losos-proxy-token-${name}";
  secrets = {
    systemd.tmpfiles.rules = [
      "d /var/secrets 0700 root root - -"
      "f ${tokenFile "den"} 0600 root root - den-token-0123456789abcdef0123456789abcdef"
      "f ${tokenFile "attic"} 0600 root root - attic-token-0123456789abcdef0123456789abcdef"
    ];
  };

  box = name: people: {
    imports = [
      ../../modules/options.nix
      ../../modules/proxy.nix
      ../../modules/credentials.nix
      secrets
    ];
    losos = {
      hostName = name;
      tpm.enable = false;
      edgeGateway = {
        tunnel.enable = true;
        tunnelEndpoint = "edge:2333";
        registrarUrl = "http://edge:8443";
        hostname = "${name}.losos.cfd";
        applianceId = name;
        tokenFile = tokenFile name;
        heartbeatInterval = "3s";
        registrar.package = lososPkgs.losos-registrar;
      };
    };
    networking.hostName = name;
    # The people file as lososd writes it: JSON, its own folder closed.
    systemd.tmpfiles.rules = [
      "d /var/lib/losos-identity 0700 root root - -"
      "C /var/lib/losos-identity/users.yml 0600 root root - ${
        pkgs.writeText "users.yml" (builtins.toJSON { users = people; })
      }"
    ];
    virtualisation.memorySize = 768;
  };
  account = {
    disabled = false;
    displayname = "Somebody";
  };
in
pkgs.testers.nixosTest {
  name = "losos-edge-sign-in";

  nodes = {
    edge = {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
        secrets
      ];
      _module.args.self.packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.cfd";
        registrarApiBind = "::";
        registrarApiPort = 8443;
        tunnelBindPort = 2333;
        tunnelPortRange = "50000-50010";
        heartbeatTtl = "30s";
        reconcileInterval = "2s";
        landing.hosts = [ "edge.losos.cfd" ];
        signIn.enable = true;
        tenants = pkgs.lib.genAttrs [ "den" "attic" ] (name: {
          hostname = "${name}.losos.cfd";
          tokenFile = tokenFile name;
        });
      };
      environment.systemPackages = [ pkgs.tcpdump ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };
    den = box "den" {
      anna = account;
      carl = account // {
        disabled = true;
      };
    };
    attic = box "attic" {
      anna = account;
      boris = account;
    };
    visitor = {
      environment.systemPackages = [ pkgs.curl ];
      virtualisation.memorySize = 512;
    };
  };

  testScript = { nodes, ... }: ''
    edge_ip = "${nodes.edge.networking.primaryIPAddress}"
  '' + builtins.readFile ./edge-sign-in.py;
}
