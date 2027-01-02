# Rootless Docker, one daemon per account (losos.docker.enable).
# Docker Swarm is LosOS's mesh cluster layer: the cluster joins or starts on
# the LAN on these daemons, with no edge required. Each of the box's three
# accounts that runs containers gets a Docker of its own, run by a homeless
# system user beside it. An edge has no such accounts and runs docker-mesh only:
#
#   docker-notshared    always on a box, for the owner's apps
#   docker-shared       while the shared side is live (lososInternal.sharedSide)
#   docker-kindashared  while the box shares with its local gateways
#   docker-mesh         the mesh Swarm's tasks only, labelled with the node
#                       name: at boot while in the mesh (cluster.enable, or
#                       an edge), else started on demand by the LAN's Swarm
#
# The daemon user is not the account: it has no home, no password, no login
# and no data of its own beyond its image store, so a container that breaks
# out lands in a user that owns nothing of the owner's. Its socket is in a
# 0700 directory of its own under /run/losos-docker/<account>, which only
# that user and root open: lososd (root) is the one way in, and no app, no
# group and no TCP port reaches it.
#
# Rootless means rootlesskit around dockerd, in a user namespace from the
# user's own sub-id range (500000 to 800000; Podman's accounts hold
# 200000 to 400000). The network is pasta: the daemon has a namespace of
# its own, and a port a container binds there is bound on the host too.
# There is no default bridge: a service runs on the host network (apps-core
# puts them there) or on a Swarm overlay, whose load balancing and encrypted
# path between boxes are docker/swarm-net.nix's. Swarm listens on every
# address of the namespace (pasta's own address differs by box) and
# advertises the box's LAN address, where pasta carries the port.
#
# KVM: where the box has /dev/kvm (0666 on NixOS), a daemon's default
# runtime is krun: crun called by that name boots each container as a small
# virtual machine of its own (libkrun), and the container's sockets are
# carried out to the daemon's namespace (TSI), so host networking holds.
# Without /dev/kvm, or with losos.docker.kvm off, it is runc.
#
# AppArmor: both runtimes stand behind a front that puts each container under
# a profile the host loaded (docker/apparmor.nix, docker/runtimes.nix).
#
# Limits: each daemon user has a systemd user manager from boot (linger),
# and dockerd asks it for a scope per container (the systemd cgroup driver).
# With cgroupfs, rootless dockerd drops every CPU, memory and process limit.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.docker;
  internal = config.lososInternal;

  # Only a box has an owner whose apps need a Docker: an edge runs the
  # mesh's alone.
  box = !config.losos.edgeGateway.enable;

  # The accounts with a daemon on this box, and each one's sub-id base.
  accounts = lib.filterAttrs (_: a: a.live) {
    notshared = {
      live = box;
      subIds = 500000;
    };
    shared = {
      live = box && internal.sharedSide;
      subIds = 600000;
    };
    kindashared = {
      live = box && internal.kindasharedSide;
      subIds = 700000;
    };
    # Always set up; started at boot only in the mesh (meshAtBoot),
    # otherwise on demand (docker/mesh-on-demand.nix).
    mesh = {
      live = true;
      subIds = 800000;
    };
  };
  meshAtBoot = cfg.mesh || config.lososInternal.swarmSide.live;
  run = account: "/run/losos-docker/${account}";

  state = account: "/var/lib/losos-docker/${account}";

  daemon = import ./docker/command.nix {
    inherit lib pkgs run state;
    inherit (config.losos.cluster) nodeName;
    pairedBox = config.lososInternal.swarmSide.box;
  };

  # The default runtime is picked at each start, so a box that gains or
  # loses /dev/kvm follows on its next boot.
  start = account: import ./docker/start.nix {
    inherit pkgs;
    inherit (swarm account) before;
    kvm = lib.boolToString cfg.kvm;
  } account (daemon account);

  manager = import ./docker/user-manager.nix { inherit pkgs lib; };
  swarm = import ./docker/swarm-unit.nix { inherit config lib pkgs; };

  user = import ./docker/user.nix;

  service = account: _: {
    name = "losos-docker-${account}";
    value = {
      description = "Rootless Docker for ${account}";
      wantedBy = lib.optional (account != "mesh" || meshAtBoot) "multi-user.target";
      # The profiles are in the kernel before the first container is.
      after = [
        "network-online.target"
        "apparmor.service"
        "linger-users.service"
      ];
      wants = [ "network-online.target" ] ++ (swarm account).wants;
      # newuidmap and newgidmap are setuid wrappers; rootlesskit finds
      # them, pasta and the rest on PATH.
      path = [
        "/run/wrappers"
        pkgs.docker
        pkgs.rootlesskit
        (import ./docker/pasta.nix { inherit pkgs account; })
        pkgs.passt
        pkgs.nftables
        pkgs.iproute2
        pkgs.util-linux
      ];
      environment = {
        XDG_RUNTIME_DIR = run account;
        HOME = state account;
        # A task runs the image the box has; losos-stack fetches new ones.
        DOCKER_SERVICE_PREFER_OFFLINE_IMAGE = "1";
      };
      serviceConfig = {
        User = "docker-${account}";
        Group = "docker-${account}";
        RuntimeDirectory = "losos-docker/${account}";
        RuntimeDirectoryMode = "0700";
        StateDirectoryMode = "0700";
        ExecStart = start account;
        ExecStopPost = manager.clear;
        Delegate = true;
        # rootlesskit alone is told to stop: a daemon whose containerd went at
        # the same moment waits 15 seconds for a new one.
        KillMode = "mixed";
        # containerd can miss its start timeout on a slow first boot.
        Restart = "always";
        RestartSec = 5;
      }
      // import ./docker/sandbox.nix
      // (swarm account).serviceConfig;
    };
  };
in
{
  imports = [
    ./docker/homes.nix
    ./docker/mesh-on-demand.nix
  ];

  config = lib.mkIf cfg.enable {
    users.users = lib.mapAttrs' user accounts;
    users.groups = lib.mapAttrs' (account: _: lib.nameValuePair "docker-${account}" { }) accounts;
    systemd.services = lib.mapAttrs' service accounts;
    systemd.generators.losos-docker = "${manager.generator (
      map (account: "docker-${account}") (lib.attrNames accounts)
    )}";
    # The Docker client for lososd's own calls and for the VM tests; it
    # reaches no daemon without DOCKER_HOST and root.
    environment.systemPackages = [ pkgs.docker-client ];
    # Root's own daemon would be a second, privileged way in.
    assertions = [
      {
        assertion = !config.virtualisation.docker.enable;
        message = "losos.docker runs Docker rootless per account; virtualisation.docker (root's daemon) must stay off.";
      }
    ];
  };
}
