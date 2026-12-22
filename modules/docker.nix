# Rootless Docker, one daemon per account (losos.docker.enable).
# Docker Swarm is LosOS's mesh cluster layer: the cluster joins or starts on
# the LAN on these daemons, with no edge required. Each of the box's three
# accounts that runs containers gets a Docker of its own, run by a homeless
# system user beside it:
#
#   docker-notshared    always, for the owner's apps
#   docker-shared       while the shared side is live (lososInternal.sharedSide)
#   docker-kindashared  while the box shares with its local gateways
#   docker-mesh         while in the mesh (cluster.enable, or an edge): the
#                       mesh Swarm's tasks only, labelled with the node name
#
# The daemon user is not the account: it has no home, no password, no login
# and no data of its own beyond its image store, so a container that breaks
# out lands in a user that owns nothing of the owner's. Its socket is in a
# 0700 directory of its own under /run/losos-docker/<account>, which only
# that user and root open: lososd (root) is the one way in, and no app, no
# group and no TCP port reaches it.
#
# Rootless means rootlesskit around dockerd, in a user namespace from the
# user's own sub-id range (500000, 600000, 700000; Podman's accounts hold
# 200000 to 400000). The network is pasta: the daemon has a namespace of
# its own, and a port a container binds there is bound on the host too.
# There are no local bridges: every service runs on the host network
# (compose.rs puts them there already). While the box is in the mesh, Swarm
# adds the pod-to-pod encrypted overlay network `losos-mesh` (created by Swarm
# init, attachable, using VXLAN 4789). Swarm listens on every address of the
# namespace (pasta's own address differs by box) and advertises the box's LAN
# address, where pasta carries the port.
#
# KVM: where the box has /dev/kvm (0666 on NixOS), a daemon's default
# runtime is krun: crun called by that name boots each container as a small
# virtual machine of its own (libkrun), and the container's sockets are
# carried out to the daemon's namespace (TSI), so host networking holds.
# Without /dev/kvm, or with losos.docker.kvm off, it is runc as before.
#
# cgroupfs: the daemon has no systemd user manager to ask for scopes, so
# containers land in the unit's own delegated cgroup and the unit's limits
# hold for all of them together.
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
    mesh = {
      live = cfg.mesh || config.losos.cluster.enable;
      subIds = 800000;
    };
  };
  # The engine label an edge finds a box's node by (compute windows).
  labels = account: lib.optional (account == "mesh") "--label=losos.node=${config.losos.cluster.nodeName}";

  run = account: "/run/losos-docker/${account}";

  # crun picks its krun handler from the name it is called by.
  krun = pkgs.runCommand "losos-krun" { } ''
    mkdir -p $out/bin
    ln -s ${pkgs.crun}/bin/crun $out/bin/krun
  '';
  state = account: "/var/lib/losos-docker/${account}";

  # The daemon, inside rootlesskit's namespaces. The flags that matter:
  # pasta copies the host's addresses in; implicit ports bind on the host;
  # /etc and /run are copied up so dockerd can write its own; no bridge, no
  # iptables (it cannot touch the host's tables, and needs none).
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
      "--iptables=false"
      "--ip6tables=false"
      "--exec-opt"
      "native.cgroupdriver=cgroupfs"
      "--add-runtime"
      "krun=${krun}/bin/krun"
    ]
    + " "
    + lib.escapeShellArgs (labels account);

  # The default runtime is picked at each start, so a box that gains or
  # loses /dev/kvm follows on its next boot.
  start = account: import ./docker/start.nix {
    inherit pkgs;
    kvm = lib.boolToString cfg.kvm;
  } account (daemon account);

  user = account: a: {
    name = "docker-${account}";
    value = {
      isSystemUser = true;
      group = "docker-${account}";
      home = "/var/empty";
      createHome = false;
      description = "Rootless Docker for ${account}";
      subUidRanges = [
        {
          startUid = a.subIds;
          count = 65536;
        }
      ];
      subGidRanges = [
        {
          startGid = a.subIds;
          count = 65536;
        }
      ];
    };
  };

  service = account: _: {
    name = "losos-docker-${account}";
    value = {
      description = "Rootless Docker for ${account}";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      # newuidmap and newgidmap are setuid wrappers; rootlesskit finds
      # them, pasta and the rest on PATH.
      path = [
        "/run/wrappers"
        pkgs.docker
        pkgs.rootlesskit
        pkgs.passt
        pkgs.iproute2
        pkgs.util-linux
      ];
      environment = {
        XDG_RUNTIME_DIR = run account;
        HOME = state account;
      };
      serviceConfig = {
        User = "docker-${account}";
        Group = "docker-${account}";
        RuntimeDirectory = "losos-docker/${account}";
        RuntimeDirectoryMode = "0700";
        StateDirectory = "losos-docker/${account}";
        StateDirectoryMode = "0700";
        ExecStart = start account;
        Delegate = true;
        # containerd can miss its start timeout on a slow first boot.
        Restart = "always";
        RestartSec = 5;
      }
      // import ./docker/sandbox.nix;
    };
  };
in
{
  config = lib.mkIf cfg.enable {
    users.users = lib.mapAttrs' user accounts;
    users.groups = lib.mapAttrs' (account: _: lib.nameValuePair "docker-${account}" { }) accounts;
    systemd.services = lib.mapAttrs' service accounts;
    # The Docker client for lososd's own calls and for the VM tests; it
    # reaches no daemon without DOCKER_HOST and root.
    environment.systemPackages = [ pkgs.docker-client ];
    # Swarm's LAN ports (manager, gossip and VXLAN overlay), while in the mesh.
    networking.firewall.allowedTCPPorts = lib.mkIf config.losos.cluster.enable [ 2377 7946 ];
    networking.firewall.allowedUDPPorts = lib.mkIf config.losos.cluster.enable [ 7946 4789 ];
    # Root's own daemon would be a second, privileged way in.
    assertions = [
      {
        assertion = !config.virtualisation.docker.enable;
        message = "losos.docker runs Docker rootless per account; virtualisation.docker (root's daemon) must stay off.";
      }
    ];
  };
}
