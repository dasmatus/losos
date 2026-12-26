# A rented machine on a hosting box, for real: the service the edge makes
# (edge/registrar/src/machines/service.json, which a unit test holds equal
# to what the registrar sends) runs the shipped runner image on the box's
# mesh daemon and boots a small Linux (swarm-machines/guest.nix).
#
# `box` hosts it, with modules/docker.nix as shipped. `home` is everything
# around it: the LAN's router and name server, another device on the LAN,
# the edge the image is fetched from, and a host on the internet. The test
# checks:
#
#   1. the box loads the runner's image from its own store, and the firewall
#      is in the daemon's namespace before the daemon is;
#   2. the machine boots, answers on the box's loopback and nowhere else,
#      and read its renter's cloud-init, which is not in the service's spec;
#   3. the guest reaches the internet host, and not the LAN's devices, the
#      box, the box's own loopback or a name server's other ports;
#   4. a lapse presses the power button, and the guest shuts down by itself;
#      renewed, it is the same machine with the same disk;
#   5. QEMU runs as its own user with no capability, in the box's eyes a
#      sub-id nothing else has.
#   6. an image that makes no disk is tried three times and then removed.
#
# No nested KVM here, so the guest runs in software (`emulate`), which is
# the one thing the service differs in, beside its size and its image.
{ pkgs }:
let
  inherit (pkgs) lib;
  packages = import ../packages.nix { inherit pkgs; };
  guest = import ./swarm-machines/guest.nix { inherit pkgs; };
  # Says it is packed, and is not.
  broken = pkgs.runCommand "broken.gz" { } "printf '\\037\\213broken' > $out";

  # A certificate authority for the length of this test.
  tls = pkgs.runCommand "swarm-machines-tls" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj /CN=edge.test \
      -addext subjectAltName=DNS:edge.test -keyout $out/key.pem -out $out/cert.pem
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
  name = "losos-swarm-machines";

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
          "edge.test,192.168.1.254"
          "internet.test,203.0.113.5"
        ];
      };
    };
    services.nginx = {
      enable = true;
      virtualHosts."edge.test" = {
        onlySSL = true;
        sslCertificate = "${tls}/cert.pem";
        sslCertificateKey = "${tls}/key.pem";
        locations."= /guest.qcow2".alias = guest;
        locations."= /broken.gz".alias = broken;
      };
      virtualHosts."internet.test" = {
        default = true;
        locations."/".return = "200 hello";
      };
    };
  };

  nodes.box = {
    imports = [ ../../modules/options.nix ];
    networking = wire [ "192.168.1.1" ] // {
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
      nameservers = lib.mkForce [ "192.168.1.254" ];
    };
    losos = {
      docker.enable = true;
      cluster.enable = true;
      cluster.nodeName = "seller-box";
      sharingMyStorage = true;
    };
    # As modules/hardening.nix has it on every box: containers are confined.
    security.apparmor.enable = true;
    lososInternal.machineImage = packages.losos-image-machine;
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
      pkgs.nftables
    ];
    virtualisation = {
      memorySize = 3072;
      cores = 2;
      diskSize = 20480; # a machine must leave the box 8 GiB
    };
  };

  testScript = ''
    spec_file = "${../../edge/registrar/src/machines/service.json}"
    ca = "${tls}/cert.pem"
  ''
  + builtins.readFile ./swarm-machines/test.py;
}
