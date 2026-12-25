# T3 Code on a box (modules/t3code.nix) with the real lososd, its plugin
# and the shipped runner image. The guest of ./swarm-machines, made to talk
# as `t3 connect` does, stands in for Debian and T3 Code (t3code/guest.nix).
#
# `box` is set to two machines; `home` is everything around it: the LAN's
# router and name server, the host the image comes from, and one on the
# internet. The test (t3code.py) checks:
#
#   1. both machines run as containers of their own, as confined as a
#      rented one, and no port of theirs is open;
#   2. GET /api/t3code has each one's sign-in code, which is neither in the
#      journal nor in what Docker shows of the container, and then says
#      that the machine is connected;
#   3. with one machine less, that one is switched off by its power button
#      and its disk is kept until the API deletes it, which it does not do
#      to the disk of the machine that still runs;
#   4. with sharing off nothing runs and the API says why; with sharing on
#      again the machine comes back signed in.
#
# No nested KVM here, so the guests run in software. They boot three times
# in all, twice at once.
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
      wire [
        "192.168.1.254"
        "203.0.113.5"
      ]
      // {
        firewall.enable = false;
      };
    services.dnsmasq = {
      enable = true;
      settings = {
        no-resolv = true;
        local = "/test/";
        host-record = [
          "images.test,192.168.1.254"
          "internet.test,203.0.113.5"
        ];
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
      # A file here is a person who typed a machine's code in.
      virtualHosts."internet.test" = {
        default = true;
        locations."/approved/".root = "/srv";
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
      # No edge here, and sharing must stay as the test sets it.
      edgeGateway.pauseSharingAfter = 0;
      t3code = {
        enable = true;
        machines = lib.mkDefault 2;
        cpu = 1;
        memoryMiB = 1024;
        diskGiB = 10;
      };
    };
    lososInternal = {
      machineImage = packages.losos-image-machine;
      t3code = {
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
    specialisation = {
      fewer.configuration.losos.t3code.machines = 1;
      alone.configuration.losos = {
        t3code.machines = 1;
        sharingMyStorage = false;
      };
    };
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
    ];
    virtualisation = {
      memorySize = 4096;
      cores = 3;
      diskSize = 65536; # a first start holds 20 GiB, and 8 GiB must stay free
    };
  };

  testScript = builtins.readFile ./t3code.py;
}
