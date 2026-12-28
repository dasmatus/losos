# nixos-test-vms config for the ports containers publish
# (modules/docker/ports.nix, backend/docker-ports).
#
# Two boxes with the firewall as shipped and a laptop on their LAN. Nothing
# comes from a registry: one busybox image, built here, is loaded from the
# store. docker-ports.py says what each part checks.
#
# KVM cannot run libkrun's guest in an emulated VM, so the containers here
# run under losos-runc. The plugin runs under it on every box.
{ pkgs }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "mkdir -p /www && echo salmon > /www/index.html && exec /bin/httpd -f -p 80 -h /www"
    ];
  };

  lan = {
    useDHCP = false;
    interfaces.eth0.useDHCP = false;
    # pasta copies the default route's interface into the daemon's namespace.
    defaultGateway = {
      address = "192.168.1.254";
      interface = "eth1";
    };
  };

  box = _: {
    imports = [
      ./patient.nix
      ./noexec-var.nix
      ../../modules/options.nix
    ];
    networking = lan;
    losos = {
      docker.enable = true;
      docker.mesh = true;
    };
    # As modules/hardening.nix has it. The rest of that module is left out: its
    # guards against processor flaws make an emulated box crawl.
    security.apparmor.enable = true;
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
    };
    # The script starts them one after the other.
    systemd.services.losos-docker-notshared.wantedBy = pkgs.lib.mkForce [ ];
    systemd.services.losos-docker-mesh.wantedBy = pkgs.lib.mkForce [ ];
    # A service of the box itself, which the firewall refuses.
    systemd.services.own = {
      wantedBy = [ "multi-user.target" ];
      script = "exec ${pkgs.busybox}/bin/httpd -f -p 7000 -h ${pkgs.writeTextDir "index.html" "own"}";
    };
    environment.etc."tiny.tar".source = image;
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
      pkgs.socat
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-docker-ports";
  globalTimeout = 7200;
  nodes = {
    a = box;
    b = box;
    laptop = {
      imports = [ ./patient.nix ];
      networking = lan // {
        # An address no LAN has, beside its own.
        interfaces.eth0.useDHCP = false;
        interfaces.eth1.ipv4.addresses = pkgs.lib.mkAfter [
          {
            address = "203.0.113.9";
            prefixLength = 24;
          }
        ];
      };
      environment.systemPackages = [
        pkgs.curl
        pkgs.socat
      ];
    };
  };
  testScript = builtins.readFile ./patient-boot.py + builtins.readFile ./docker-ports.py;
}
