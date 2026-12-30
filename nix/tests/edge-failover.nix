# Edge failover over hivemind (edge/registrar/src/failover.rs,
# backend/hivemind-server/src/{edge,held_tls}.rs, modules/hivemind-tls.nix).
#
#   * `acme`  — Pebble and the visitor, as in edge-passthrough.nix;
#   * `edge`  — the registrar, Traefik and the tunnel, two tenants;
#   * `home`  — mattbox, which ends its own TLS and gets busy;
#   * `spare` — sparebox, which shares its storage and stands in.
#
# 1. Both boxes get their own certificates; the owner pairs them.
# 2. home's certificate reaches spare over the paired link, spare holds it
#    for nginx and says so in its heartbeat.
# 3. home is busy for a minute: the heartbeat's answer names spare as a
#    candidate, home hands it a person, and the edge sends home's name to
#    spare's tunnel. The visitor gets spare's page under home's certificate,
#    still passed through.
# 4. Calm for five minutes, home gets its name back.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  testCa = "${pkgs.path}/nixos/tests/common/acme/server/ca.cert.pem";
  hosts = {
    home = "mattbox.losos.cfd";
    spare = "sparebox.losos.cfd";
  };
  tokens = {
    home = "home-token-0123456789abcdef0123456789";
    spare = "spare-token-0123456789abcdef0123456789";
  };
  tokenFile = n: "/var/secrets/losos-proxy-token-${n}";
  secrets = {
    systemd.tmpfiles.rules = [
      "d /var/secrets 0700 root root - -"
      "f ${tokenFile "home"} 0600 root root - ${tokens.home}"
      "f ${tokenFile "spare"} 0600 root root - ${tokens.spare}"
    ];
  };

  box =
    name: id: sharing:
    { nodes, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/proxy.nix
        ../../modules/credentials.nix
        ../../modules/hivemind.nix
        secrets
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        sharingMyStorage = sharing;
        # What runs hivemind on a box that keeps no one else's files.
        sharingLocally = !sharing;
        hivemind.package = lososPkgs.losos-hivemind;
        edgeGateway = {
          tunnel.enable = true;
          tunnelEndpoint = "edge:2333";
          registrarUrl = "http://edge:8443";
          hostname = hosts.${name};
          applianceId = id;
          tokenFile = tokenFile name;
          heartbeatInterval = "3s";
          registrar.package = lososPkgs.losos-registrar;
          tlsPassthrough.acmeServer = "https://acme.test/dir";
        };
      };
      security.pki.certificateFiles = [ testCa ];
      networking.hostName = name;
      networking.hosts.${nodes.edge.networking.primaryIPAddress} = [ hosts.${name} ];
      networking.extraHosts = ''
        ${nodes.home.networking.primaryIPAddress} home.local
        ${nodes.spare.networking.primaryIPAddress} spare.local
      '';
      systemd.timers.losos-public-tls.wantedBy = pkgs.lib.mkForce [ ];
      services.nginx = {
        enable = true;
        virtualHosts."losos-front" = {
          default = true;
          listen = [
            {
              addr = "0.0.0.0";
              port = 80;
            }
            {
              addr = "127.0.0.1";
              port = 8482;
            }
          ];
          locations."/".extraConfig = ''
            return 200 "served-by=${name}\n";
          '';
        };
      };
      environment.systemPackages = [
        pkgs.jq
        pkgs.openssl
        pkgs.socat
      ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-edge-failover";

  nodes = {
    acme =
      { nodes, ... }:
      {
        imports = [ "${pkgs.path}/nixos/tests/common/acme/server" ];
        networking.hosts.${nodes.edge.networking.primaryIPAddress} = builtins.attrValues hosts;
        environment.systemPackages = [
          pkgs.curl
          pkgs.openssl
        ];
        virtualisation.memorySize = 768;
      };
    edge = _: {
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
        reconcileInterval = "2s";
        tenants.mattbox = {
          hostname = hosts.home;
          tokenFile = tokenFile "home";
        };
        tenants.sparebox = {
          hostname = hosts.spare;
          tokenFile = tokenFile "spare";
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };
    home = box "home" "mattbox" false;
    spare = box "spare" "sparebox" true;
  };

  testScript = builtins.readFile ./edge-failover.py;
}
