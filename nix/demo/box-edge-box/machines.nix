# The machines of the box, edge, box demos (demo.nix and netboot.nix): a LosOS
# box by its name, and the edge gateway, on the demos' network.
{
  pkgs,
  lososPkgs ? import ../../packages.nix { inherit pkgs; },
}:

let
  # The VMs' network: 192.168.77.0/24, boxa .1, boxb .2, edge .3. Number 77
  # rather than the default 1 keeps it off the 192.168.1.0/24 so many home
  # networks use, because a host tap from an older demo run sits on it at
  # .254: the test driver plugs a tap named vde-tap77 into this network
  # when one exists.
  vlans = [ 77 ];

  # Where the cloud stand-in would answer, and what it says there.
  cloudPort = 11000;
  standIn =
    name:
    pkgs.writeTextDir "status.php" (
      builtins.toJSON {
        installed = true;
        productname = "LosOS Cloud";
        box = name;
        note = "light demo stand-in; the full demo runs the real LosOS Cloud";
      }
    );

  box =
    name:
    { pkgs, ... }:
    {
      imports = [
        ../../../modules/options.nix
        ../../../modules/daemon.nix
        ../../../modules/containers.nix
        ../../../modules/mdns.nix
        ../../../modules/proxy.nix
      ];
      networking.hostName = name;
      losos = {
        hostName = name;
        backend.package = lososPkgs.losos-ctl;
        admin.ui = lososPkgs.losos-admin-ui;
        # `<name>.local` and the `_losos._tcp` advert a real box announces
        # (modules/configuration.nix, which these VMs leave out).
        mdns = {
          enable = true;
          services.losos = ''
            Name=%H
            Type=_losos._tcp
            Port=80
          '';
        };
        # LosOS Login (modules/identity.nix) is not in these VMs; the admin
        # pages are opened with the box's spare key, as its sign-in allows.
        identity.enable = false;
        # The stock options: the configured edge is the public one, which
        # this network cannot reach, and the tokens are minted by lososd.
        # Only the heartbeat is quicker than a real box's 30 s, so the demo
        # does not wait on it.
        edgeGateway = {
          tunnel.enable = true;
          heartbeatInterval = "5s";
          registrar.package = lososPkgs.losos-registrar;
        };
      };
      systemd.services.losos-cloud-stand-in = {
        description = "stand-in for LosOS Cloud on its loopback port (light demo only)";
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = "${pkgs.python3}/bin/python3 -m http.server ${toString cloudPort} --bind 127.0.0.1 --directory ${standIn name}";
          DynamicUser = true;
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
        inherit vlans;
      };
    };

  edge =
    { lib, ... }:
    {
      imports = [
        ../../../modules/options.nix
        ../../../modules/edge.nix
        ../../../modules/edge-gateway.nix
      ];
      _module.args.self = {
        packages.x86_64-linux = {
          inherit (lososPkgs) losos-registrar losos-admin-ui;
        };
      };
      networking.hostName = "edge";
      # The test framework gives root a password of its own.
      users.users.root.initialPassword = lib.mkForce null;
      losos.edgeGateway = {
        appliance.enable = true;
        registrarApiPort = 8443;
        tunnelPortRange = "50000-50010";
        reconcileInterval = "2s";
        heartbeatTtl = "30s";
      };
      virtualisation = {
        memorySize = 1024;
        cores = 2;
        inherit vlans;
      };
    };
in
{
  inherit box edge vlans;
}
