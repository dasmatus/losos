# The boxes of the Swarm tests (swarm-hivemind.nix, swarm-volumes.nix):
# three with the real lososd, hivemind and the mesh's rootless Docker
# (docker-mesh), in the mesh (losos.cluster.enable) with no edge. swarm-boxes.py is their script's
# common start: they pair, and form one Swarm by themselves.
{ pkgs }:
let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in
rec {
  names = [
    "alpha"
    "beta"
    "gamma"
  ];

  box =
    name:
    { nodes, lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/hivemind.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ../../modules/autoprovision.nix
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        hivemind.package = lososPkgs.losos-hivemind;
        backend.package = lososPkgs.losos-ctl;
        autoprovision.enable = true;
        autoprovision.box = name;
        docker.enable = true;
        cluster.enable = true;
        cluster.nodeName = name;
      };
      networking = {
        hostName = lib.mkForce name;
        # The test's web service. On a real box Traefik holds the apps' ports.
        firewall.allowedTCPPorts = [ 18080 ];
        # The test network has no mDNS; name every box as mDNS would.
        extraHosts = lib.concatMapStrings (n: ''
          ${nodes.${n}.networking.primaryIPAddress} ${n}.local
        '') names;
        # pasta copies the default route's interface into the daemon's
        # namespace: make that the LAN, as on a real box.
        useDHCP = false;
        interfaces.eth0.useDHCP = false;
        defaultGateway = {
          address = "192.168.1.254";
          interface = "eth1";
        };
      };
      # The configuration repository the installer leaves behind.
      systemd.services.config-tree = {
        wantedBy = [ "multi-user.target" ];
        before = [ "lososd.service" ];
        unitConfig.ConditionPathExists = "!/etc/nixos/.git";
        serviceConfig.Type = "oneshot";
        path = [ pkgs.git ];
        script = ''
          mkdir -p /etc/nixos/modules
          cd /etc/nixos
          printf '{ ... }:\n{\n  losos.hostName = "mesh";\n}\n' > modules/overrides.nix
          git init -q -b main
          git add -A
          git -c user.name=LosOS -c user.email=losos@box.local commit -qm "The box as installed"
        '';
      };
      environment.systemPackages = [
        pkgs.socat
        pkgs.curl
        pkgs.jq
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
      };
    };
}
