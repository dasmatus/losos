# nixos-test-vms config for the containers' AppArmor profiles
# (modules/docker/apparmor.nix, modules/docker/runtime.nix).
#
# `box` runs AppArmor by default, `plain` has it switched off. Nothing comes from a
# registry: one busybox image, built here, is loaded from the store. The
# script, docker-apparmor.py, says what each part checks.
#
# KVM cannot run libkrun's guest in an emulated VM, so for krun the test sees
# the monitor start and run in its profile with nothing refused; a guest's own
# workload needs a real machine.
{ pkgs, commonHardening }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sleep"
      "1000000"
    ];
  };

  box = hardening: _: {
    imports = [
      ../../modules/options.nix
      commonHardening
      ../../modules/hardening.nix
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
    # pasta needs a default route; the LAN is the one a real box has.
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
      firewall.enable = false;
    };
    losos = {
      docker.enable = true;
      inherit hardening;
      # No lososd here: the hardening module sandboxes it only if it exists.
      backend.package = null;
    };
    # Refusals land in the journal with their profile's name.
    security.audit.enable = true;
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
    };
    environment.systemPackages = [ pkgs.curl ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-docker-apparmor";
  nodes = {
    box = box { };
    plain = box { apparmor = false; };
  };
  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./docker-apparmor.py;
}
