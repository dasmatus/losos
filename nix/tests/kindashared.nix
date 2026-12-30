# "Share with this network's edge gateways" with a gateway on the network
# (losos.sharingLocally, modules/docker/gateway-join.nix,
# modules/edge-open-swarm.nix).
#
# Three VMs on one LAN:
#   * `gateway`: a LosOS edge gateway as the losos-disk-edge-qcow2 image has
#     it. A bare /health responder beside it, on 8444, stands in for an edge
#     the box only reaches by its configured URL.
#   * `box`: the real lososd, nginx, LosOS Login, hivemind, rootless Docker
#     and the built admin UI, with mDNS.
#   * `laptop`: someone on the LAN with a browser, for the pictures.
#
# The script (kindashared.py) checks, in order:
#   1. with no gateway the switch is accepted, hivemind and the Swarm start,
#      and the box manages a Swarm of its own;
#   2. a gateway appears: the box moves to its Swarm as a worker, by itself,
#      and a service the gateway schedules runs on the box;
#   3. the gateway gets another address and the box follows it;
#   4. the switch goes off: the box leaves the Swarm and hivemind stops.
#
# What an Apply does is real apart from the build: the rebuild unit switches
# to the system that was built beforehand for the overrides.nix it finds.
{ pkgs }:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;

  # lososd's rebuild unit runs this in place of nixos-rebuild.
  switchBuilt = pkgs.writeShellScriptBin "nixos-rebuild" ''
    set -eu
    system=$(readlink -f /run/booted-system)
    if ${pkgs.gnugrep}/bin/grep -q 'sharingLocally = true' /etc/nixos/modules/overrides.nix; then
      system=$system/specialisation/sharing
    fi
    mkdir -p /nix/var/nix/profiles
    ln -sfn "$system" /nix/var/nix/profiles/system
    exec "$system/bin/switch-to-configuration" test
  '';

  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "echo from-the-gateway > /index.html && exec /bin/httpd -f -p 18080 -h /"
    ];
  };

  plainEdgeRoot = pkgs.runCommand "plain-edge-root" { } ''
    mkdir -p $out
    echo ok > $out/health
  '';

  # pasta copies the default route's interface into the daemon's namespace:
  # make that the LAN, as on a real machine.
  lan = {
    imports = [ ./patient.nix ];
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
    };
    time.timeZone = "UTC";
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      vlans = [ 1 ];
    };
  };

  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1280;
          height = 800;
          shots = [
            {
              name = "mesh";
              path = "/mesh";
              waitFor = {
                role = "switch";
                name = "Share with this network's edge gateways";
              };
              steps = [ { sleep = 4000; } ];
              fullPage = true;
            }
          ];
        }
        // attrs
      )
    );
  plans = {
    light = plan "light" { };
    dark = plan "dark" { colorScheme = "dark"; };
    phone = plan "phone" {
      width = 390;
      height = 844;
    };
  };
in

pkgs.testers.nixosTest {
  name = "losos-kindashared";
  globalTimeout = 4 * 3600;

  nodes.gateway =
    { lib, ... }:
    {
      imports = [
        lan
        ../../modules/options.nix
        ../../modules/edge.nix
        ../../modules/edge-gateway.nix
      ];
      _module.args.self.packages.x86_64-linux = {
        inherit (lososPkgs) losos-registrar;
      };
      users.users.root.initialPassword = lib.mkForce null;
      losos.edgeGateway = {
        appliance.enable = true;
        manage.ui = null;
        registrarApiPort = 8443;
        tunnelPortRange = "50000-50010";
        reconcileInterval = "2s";
      };
      systemd.services.losos-plain-edge = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = "${pkgs.python3}/bin/python3 -m http.server 8444 --bind :: --directory ${plainEdgeRoot}";
          DynamicUser = true;
        };
      };
      networking.firewall.allowedTCPPorts = [ 8444 ];
      environment.systemPackages = [ pkgs.jq ];
    };

  nodes.box =
    { lib, ... }:
    {
      imports = [
        lan
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/mdns.nix
        ../../modules/hivemind.nix
      ];
      losos = {
        hostName = "kitchenbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        hivemind.package = lososPkgs.losos-hivemind;
        docker.enable = true;
        docker.volumes.package = lososPkgs.losos-volumes;
        admin.ui = ui;
        git.enable = false;
        # The bare edge: configured, so not one of this network.
        proxy.registrarUrl = "http://gateway.local:8444";
        mdns.enable = true;
      };
      specialisation.sharing.configuration.losos.sharingLocally = true;
      # First, so it shadows the real nixos-rebuild; git and the rest of
      # lososd's path stay for the settings commit.
      systemd.services.lososd.path = lib.mkBefore [ switchBuilt ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      networking.firewall.allowedTCPPorts = [ 18080 ];
      virtualisation.memorySize = lib.mkForce 3072;
    };

  nodes.laptop = {
    imports = [ screens.browser ];
    environment.systemPackages = [ pkgs.curl ];
    environment.etc = lib.mapAttrs' (
      name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
    ) plans;
    time.timeZone = "UTC";
    virtualisation.vlans = [ 1 ];
  };

  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./patient-boot.py
  + builtins.readFile ./kindashared.py;
}
