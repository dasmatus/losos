# T3 Code's machine on a box (modules/t3code.nix) with the real lososd, its
# plugin, the shipped runner image and the disk of tools. The guest of
# ./swarm-machines, made to talk as the worker's unit does, stands in for
# Ubuntu (t3code/guest.nix). ./t3code-edge.nix has the edge and its agents.
#
# `home` is everything around the box: the LAN's router and name server, and
# the host the image comes from. The test (t3code.py) checks:
#
#   1. the machine is a container as confined as a rented one, its secret is
#      on its cloud-init disk and nowhere else, and it reaches neither the
#      box nor the LAN;
#   2. its port is open to the box's tunnel and shut to the LAN;
#   3. GET /api/t3code says that it takes agents;
#   4. with sharing off it does not run and the API says why, and with
#      sharing on again it is back with the same disk;
#   5. with T3 Code off its power button switches it off, and the disk is
#      kept until the API deletes it, which it does not do before that.
#
# No nested KVM here, so the guest runs in software. It boots twice.
{ pkgs }:
let
  inherit (pkgs) lib;
  packages = import ../packages.nix { inherit pkgs; };
  guest = import ./t3code/guest.nix { inherit pkgs; };

  # A certificate authority for the length of this test.
  tls = pkgs.runCommand "t3code-tls" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj /CN=images.test \
      -addext subjectAltName=DNS:images.test -keyout $out/key.pem -out $out/cert.pem
  '';

  wire = address: {
    useDHCP = false;
    interfaces.eth0.useDHCP = false;
    interfaces.eth1.ipv4.addresses = lib.mkForce (
      map (one: {
        address = one;
        prefixLength = 24;
      }) address
    );
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-t3code";
  globalTimeout = 3 * 3600;

  nodes.home = {
    networking =
      wire [ "192.168.1.254" ]
      // {
        firewall.enable = false;
      };
    services.dnsmasq = {
      enable = true;
      settings = {
        no-resolv = true;
        local = "/test/";
        host-record = "images.test,192.168.1.254";
      };
    };
    services.nginx = {
      enable = true;
      virtualHosts."images.test" = {
        onlySSL = true;
        sslCertificate = "${tls}/cert.pem";
        sslCertificateKey = "${tls}/key.pem";
        locations."= /guest.qcow2".alias = guest;
      };
    };
  };

  nodes.box = {
    imports = [
      ../../modules/options.nix
      ../../modules/credentials.nix
      ../../modules/daemon.nix
    ];
    networking = wire [ "192.168.1.1" ] // {
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
      nameservers = lib.mkForce [ "192.168.1.254" ];
    };
    losos = {
      tpm.enable = false;
      backend.package = packages.losos-ctl;
      backend.plugins = packages.losos-plugins;
      docker.enable = true;
      cluster.enable = true;
      cluster.nodeName = "t3-box";
      sharingMyStorage = lib.mkDefault true;
      # The edge does not answer, and sharing must stay as the test sets it.
      edgeGateway = {
        pauseSharingAfter = 0;
        tokenFile = "/etc/edge-token";
        registrar.package = packages.losos-registrar;
      };
      t3code = {
        enable = lib.mkDefault true;
        cpu = 1;
        memoryMiB = 1024;
        diskGiB = 10;
      };
    };
    lososInternal = {
      machineImage = packages.losos-image-machine;
      t3code = {
        worker = packages.losos-t3-worker;
        image = "https://images.test/guest.qcow2";
        emulate = true;
        extraRunArgs = [
          "--mount=type=bind,src=${tls}/cert.pem,dst=/ca.pem,readonly"
          "--env=SSL_CERT_FILE=/ca.pem"
        ];
      };
    };
    # As modules/hardening.nix has it on every box: containers are confined.
    security.apparmor.enable = true;
    environment.etc."edge-token".text = "edge-secret-of-this-box";
    specialisation = {
      off.configuration.losos.t3code.enable = false;
      alone.configuration.losos.sharingMyStorage = false;
    };
    environment.systemPackages = [
      pkgs.curl
      packages.losos-registrar
    ];
    virtualisation = {
      memorySize = 4096;
      cores = 3;
      diskSize = 65536; # a first start holds 20 GiB, and 8 GiB must stay free
    };
  };

  testScript = builtins.readFile ./t3code.py;
}
