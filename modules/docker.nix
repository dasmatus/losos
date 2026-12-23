# Rootless Docker, one daemon per account (losos.docker.enable).
# Docker Swarm is LosOS's mesh cluster layer: the cluster joins or starts on
# the LAN on these daemons, with no edge required. Each of the box's three
# accounts that runs containers gets a Docker of its own, run by a homeless
# system user beside it:
#
#   docker-notshared    always, for the owner's apps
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
# There is no default bridge: a service runs on the host network (compose.rs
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

  # The accounts with a daemon on this box, and each one's sub-id base.
  accounts = lib.filterAttrs (_: a: a.live) {
    notshared = {
      live = true;
      subIds = 500000;
    };
    shared = {
      live = internal.sharedSide;
      subIds = 600000;
    };
    kindashared = {
      live = internal.kindasharedSide;
      subIds = 700000;
    };
    # Always set up; started at boot only in the mesh (meshAtBoot),
    # otherwise on demand (docker/mesh-on-demand.nix).
    mesh = {
      live = true;
      subIds = 800000;
    };
  };
  meshAtBoot = cfg.mesh || config.losos.cluster.enable;
  # What a node says of itself: its name to an edge, and to paired boxes.
  labels = account: lib.optional (account == "mesh") "--label=losos.node=${config.losos.cluster.nodeName}"
    ++ lib.optional (account == "mesh" && config.losos.autoprovision.enable) "--label=losos.box=${config.losos.autoprovision.box}";

  run = account: "/run/losos-docker/${account}";

  state = account: "/var/lib/losos-docker/${account}";

  # The daemon, inside rootlesskit's namespaces. The flags that matter:
  # pasta copies the host's addresses in; implicit ports bind on the host;
  # /etc and /run are copied up so dockerd can write its own; no bridge; the
  # iptables are the namespace's own, never the host's, and overlays need
  # them. An overlay's packets leave room for the data path's two headers.
  daemon =
    account:
    lib.escapeShellArgs [
      "${pkgs.rootlesskit}/bin/rootlesskit"
      "--net=pasta"
      "--port-driver=implicit"
      "--copy-up=/etc"
      "--copy-up=/run"
      "--state-dir=${run account}/rootlesskit"
      "--propagation=rslave"
      (if account == "mesh" then import ./docker/fence.nix { inherit pkgs; } else "${pkgs.docker}/bin/dockerd")
      "--host=unix://${run account}/docker.sock"
      "--data-root=${state account}/data"
      "--exec-root=${run account}/exec"
      "--pidfile=${run account}/docker.pid"
      "--bridge=none"
      "--iptables=true"
      "--ip6tables=false"
      "--default-network-opt=overlay=com.docker.network.driver.mtu=1350"
      "--exec-opt"
      "native.cgroupdriver=systemd"
      # A stack file has no word for it, so the daemon says it for all.
      "--no-new-privileges"
    ]
    + " "
    + lib.escapeShellArgs (import ./docker/runtimes.nix { inherit pkgs; } ++ labels account);

  # The default runtime is picked at each start, so a box that gains or
  # loses /dev/kvm follows on its next boot.
  start = account: import ./docker/start.nix {
    inherit pkgs;
    kvm = lib.boolToString cfg.kvm;
  } account (daemon account);

  manager = import ./docker/user-manager.nix { inherit pkgs lib; };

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
      wants = [ "network-online.target" ];
      # newuidmap and newgidmap are setuid wrappers; rootlesskit finds
      # them, pasta and the rest on PATH.
      path = [
        "/run/wrappers"
        pkgs.docker
        pkgs.rootlesskit
        (import ./docker/pasta.nix { inherit pkgs account; })
        pkgs.passt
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
        # containerd can miss its start timeout on a slow first boot.
        Restart = "always";
        RestartSec = 5;
      }
      // import ./docker/sandbox.nix
      // import ./docker/swarm-unit.nix { inherit config lib pkgs; } account;
    };
  };
in
{
  imports = [ ./docker/mesh-on-demand.nix ];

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
    networking.firewall.allowedTCPPorts = lib.mkIf config.losos.cluster.enable [ 2377 7946 ];
    networking.firewall.allowedUDPPorts = lib.mkIf config.losos.cluster.enable [ 7946 ];
    # Root's own daemon would be a second, privileged way in.
    assertions = [
      {
        assertion = !config.virtualisation.docker.enable;
        message = "losos.docker runs Docker rootless per account; virtualisation.docker (root's daemon) must stay off.";
      }
    ];
  };
}
