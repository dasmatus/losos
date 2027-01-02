# nixos-test-vms config for the people an edge gateway keeps for its boxes.
#
# Two VMs: `edge`, a local edge gateway with its manage page, and `box`, which
# joined it and signs people in with its own LosOS Login. A person made at the
# gateway signs in on the box itself, which no unit test can show.
#
# Asserts what edge/registrar/src/server/manage/people.rs,
# backend/people-core/src/shared_take.rs and backend/sections.json promise:
#   1. a box that joins keeps its people while the gateway has none;
#   2. someone added at the gateway signs in on the box, with their access;
#   3. the box refuses to change people itself (409), its spare key included,
#      and nobody but the gateway reads the hashes;
#   4. a password they change on the box reaches the gateway, which sends it
#      on, and the gateway's page never shows a hash;
#   5. an account the box had is put on every box with the password it has;
#   6. a suspension and a removal at the gateway end the access, and the
#      person who claimed the box keeps theirs;
#   7. once the box left, its people are its own to change.
{
  pkgs,
  lososPkgs ? import ../packages.nix { inherit pkgs; },
  # edge-passkey.nix runs its own script on the same two machines.
  name ? "losos-edge-people",
  script ? ./edge-people.py,
}:

let
  token = "test-proxy-token-0123456789abcdef";
  tokenFile = "/var/secrets/losos-proxy-token";
  secretFiles.systemd.tmpfiles.rules = [
    "d /var/secrets 0700 root root - -"
    "f ${tokenFile} 0600 root root - ${token}"
  ];
  ui = pkgs.runCommand "stub-admin-ui" { } ''
    mkdir -p $out/manage
    echo "admin ui" | tee $out/index.html > $out/manage/index.html
  '';
in

pkgs.testers.nixosTest {
  inherit name;

  nodes = {
    edge = {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
        secretFiles
      ];
      _module.args.self.packages.x86_64-linux = {
        inherit (lososPkgs) losos-registrar;
        losos-admin-ui = ui;
      };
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
          inherit tokenFile;
        };
        signIn.enable = true;
        manage = {
          enable = true;
          inherit ui;
        };
        lan = {
          advertise = true;
          url = "http://edge:8443";
          tunnelEndpoint = "edge:2333";
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };

    box = {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ../../modules/identity.nix
        ../../modules/mdns.nix
        ../../modules/proxy.nix
        secretFiles
      ];
      losos = {
        hostName = "office-box";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = ui;
        configRepo.enable = false;
        mdns.enable = true;
        edgeGateway = {
          tunnel.enable = true;
          tunnelEndpoint = "edge:2333";
          registrarUrl = "http://edge:8443";
          hostname = "office-box.example.test";
          applianceId = "office-box";
          inherit tokenFile;
          heartbeatInterval = "3s";
          registrar.package = lososPkgs.losos-registrar;
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };
  };

  testScript = builtins.readFile ./edge-people-start.py + "\n" + builtins.readFile script;
}
