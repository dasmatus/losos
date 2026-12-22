# The compute mesh: Docker Swarm on the box's rootless daemons.
#
# Swarm runs on the daemons in modules/docker.nix, gated on
# losos.cluster.enable, off by default. The box's own services never run in
# it: a mesh outage must not take them down, and modules/updates.nix reboots
# unconditionally at 00:07. They are host units, and the owner's apps are
# rootless containers of this box alone (modules/apps/, modules/quadlets.nix).
#
# The mesh talks over Docker's own ports (modules/docker.nix opens them):
# 2377/TCP for managers and 7946/TCP+UDP for gossip. An edge-connected box
# runs losos-mesh-join.service to fetch its worker token from the edge
# registrar and join at losos.cluster.serverAddr; a LAN-only Swarm uses
# lososd's /api/swarm routes and needs no edge, registrar or serverAddr check.
#
# The compute window travels with the edge join (joinArgs) because the edge
# is what enforces it; the unit runs again when its arguments change.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.cluster;

  meshEnabled = cfg.enable;

  registrar = config.losos.edgeGateway.registrar.package;
  applianceId = config.losos.edgeGateway.applianceId;

  # Same rule the SPA's regex and lososd's valid_hhmm enforce, applied a third
  # time at eval: overrides.nix is a file, and a file can be edited by hand or
  # restored from an older generation without ever passing through
  # POST /api/apply. builtins.match anchors the whole string.
  validWindow = s: builtins.match "([01][0-9]|2[0-3]):[0-5][0-9]" s != null;

  # Docker Swarm join takes host:port, while serverAddr keeps its URL shape.
  swarmManager = lib.removePrefix "http://" (lib.removePrefix "https://" cfg.serverAddr);

  meshTokenDir = builtins.dirOf (toString cfg.tokenFile);

  # --token-file and --out-token-file are paths read at runtime, not secrets,
  # so they are safe on a command line that lands in the world-readable store —
  # which this one does twice over, in the unit's script and in joinArgsFile
  # below. Same shape as modules/proxy.nix's announceArgs.
  # The discovered edge when the box has no override: lososd writes it to
  # /run/losos/edge-path.env. An explicit registrarUrl still wins, so tests
  # that name an edge keep working with no lososd path file.
  joinRegistrar =
    if config.losos.edgeGateway.registrarUrl != null then
      lib.escapeShellArg config.losos.edgeGateway.registrarUrl
    else
      "\"$LOSOS_EDGE_PATH_URL\"";

  joinArgs = lib.concatStringsSep " " [
    "join"
    "--registrar-url"
    joinRegistrar
    "--appliance-id"
    (lib.escapeShellArg applianceId)
    "--node-name"
    (lib.escapeShellArg cfg.nodeName)
    "--token-file"
    (lib.escapeShellArg (toString config.losos.edgeGateway.tokenFile))
    "--out-token-file"
    (lib.escapeShellArg (toString cfg.tokenFile))
    "--share-compute"
    (if cfg.shareCompute then "true" else "false")
    # The zone the two bounds below are wall-clock times IN. It has to travel
    # with them: the edge writes the NoSchedule taint (it is the only node the
    # NodeRestriction admission plugin lets write it) and therefore compares the
    # window against the EDGE's clock. An edge VPS runs UTC and this appliance
    # ships Europe/Berlin, so before the zone was sent a 23:00-07:00 window
    # entered by the owner was enforced 00:00-08:00 in winter and 01:00-09:00 in
    # summer, sliding an hour at each DST change — handing strangers' pods the
    # first hours of that owner's working day, which is the exact thing this
    # feature exists to prevent.
    #
    # config.time.timeZone rather than the losos namespace on purpose: this must
    # be the zone the box's own clock actually uses, and that is the value the
    # rest of NixOS reads.
    "--window-tz"
    (lib.escapeShellArg config.time.timeZone)
    "--window-start"
    (lib.escapeShellArg cfg.computeWindow.start)
    "--window-end"
    (lib.escapeShellArg cfg.computeWindow.end)
    # The edge answers with the supervisor endpoint it believes in. Handing it
    # ours lets the client warn when the two disagree, which is what an
    # operator who moved losos.edgeGateway.cluster.advertiseAddr without updating
    # losos.cluster.serverAddr gets instead of a box that silently joins
    # nothing.
    "--expect-server-addr"
    (lib.escapeShellArg cfg.serverAddr)
    # Whether the edge may sell virtual machines on this box
    # (losos.vms.host, which takes effect only while the box shares its
    # storage). Turning sharing on or off changes these arguments, so the
    # join runs again and the edge hears of it.
    "--host-vms"
    (if config.lososInternal.vmHost then "true" else "false")
  ];

  # The rendered arguments as a file, so the unit can compare what it is about
  # to send against what it last sent. Every byte of it is already in the
  # world-readable store (the credentials are paths, read at run time), so this
  # is a copy, not a leak.
  joinArgsFile = pkgs.writeText "losos-mesh-join-args" joinArgs;

  # The stamp: the arguments the last SUCCESSFUL join sent. It sits beside the
  # mesh token on purpose. The pair has to be destroyed by the same events —
  # a reinstall wipes /persist and takes both — because the two halves fail in
  # opposite directions: a stamp that outlives its token is a box holding a
  # "nothing to do" marker and no credential, and a token that outlives its
  # stamp costs one redundant re-join. The script tests the token first, so
  # only the second, cheap direction is even reachable.
  joinStamp = "${meshTokenDir}/losos-mesh-join.args";
in
{
  config = lib.mkMerge [
    # ── What the k3s of older builds left behind ───────────────────────────
    # Boxes ran a local k3s once. Its state is only a cluster that no longer
    # exists: the apps' files are in the data domains, which this leaves
    # alone. `!` keeps it to boot, when nothing is mounted in those folders.
    {
      systemd.tmpfiles.rules = map (dir: "R! ${dir}") [
        "/var/lib/rancher/k3s"
        "/var/lib/containerd"
        "/var/lib/losos/k3s-static-pods"
        "/persist/etc/rancher"
      ];
    }

    # ── MESH cluster: Docker Swarm ─────────────────────────────────────────
    (lib.mkIf meshEnabled (lib.mkMerge [
      {
      losos.docker.enable = lib.mkDefault true;
      assertions = [
        {
          assertion = config.losos.docker.enable;
          message = "losos.cluster.enable requires losos.docker.enable: the mesh runs on Docker Swarm.";
        }
        {
          assertion = cfg.nodeName != "" && cfg.nodeName != "losos" && cfg.nodeName != "mattbox";
          message = ''
            losos.cluster.nodeName must not be empty or a stock name ("losos",
            or "mattbox" which older appliances shipped): every appliance
            ships losos.hostName = "losos", so the second box to join collides
            permanently. Set losos.edgeGateway.applianceId (or
            losos.cluster.nodeName) to something unique.
          '';
        }
        {
          assertion = validWindow cfg.computeWindow.start && validWindow cfg.computeWindow.end;
          message = ''
            losos.cluster.computeWindow.start and .end must be HH:MM,
            00:00-23:59 (got "${cfg.computeWindow.start}" and
            "${cfg.computeWindow.end}"). The registrar rejects a malformed
            window with a 400, so catching it here is the difference between a
            failed rebuild and a box that joins without the window it was
            configured for.
          '';
        }
      ];
      }

      # An edge-connected box fetches the Swarm worker join token from the
      # edge registrar and joins the Swarm manager. LAN-only Swarms start or
      # join through lososd's /api/swarm routes and need no unit here.
      (lib.mkIf config.losos.edgeGateway.tunnel.enable {
        systemd.services.losos-mesh-join = {
          description = "losos mesh join — fetch the Swarm join token from the edge registrar and join";
          wantedBy = [ "multi-user.target" ];
          after = [
            "network-online.target"
            "losos-docker-notshared.service"
          ];
          wants = [ "network-online.target" ];
          requires = [ "losos-docker-notshared.service" ];

          environment = {
            DOCKER_HOST = "unix:///run/losos-docker/notshared/docker.sock";
          };

          path = [
            pkgs.coreutils
            pkgs.diffutils
            pkgs.docker-client
            pkgs.gnugrep
          ];

          # WHY THERE IS NO ConditionX ON THIS UNIT: the arguments are part of
          # the unit file, so a changed window restarts it. The decision lives
          # in the script, where both outcomes end in active (exited).
          script = ''
            set -eu

            install -d -m 0700 ${lib.escapeShellArg meshTokenDir}

            # -s, not -e: a zero-byte token must re-join rather than lock the
            # box out of the mesh forever.
            if [ -s ${lib.escapeShellArg (toString cfg.tokenFile)} ] \
              && cmp -s ${joinArgsFile} ${lib.escapeShellArg joinStamp}; then
              echo "mesh join: token held and enrolment unchanged; not re-joining"
            else
              ${registrar}/bin/losos-registrar ${joinArgs}
              install -m 0600 ${joinArgsFile} ${lib.escapeShellArg joinStamp}
            fi

            # The token is now a Swarm worker join token. Unless this daemon
            # is already in a Swarm, join the manager the registrar named.
            if docker info --format '{{.Swarm.LocalNodeState}}' 2>/dev/null | grep -qx active; then
              echo "mesh join: already in a Swarm; not re-joining"
              exit 0
            fi
            docker swarm join --token "$(cat ${lib.escapeShellArg (toString cfg.tokenFile)})" ${lib.escapeShellArg swarmManager}
          '';

          serviceConfig = {
            Type = "oneshot";
            RemainAfterExit = true;
            EnvironmentFile = "-/run/losos/edge-path.env";
            Restart = "on-failure";
            RestartSec = "5min";
            UMask = "0077";
            PrivateTmp = true;
            NoNewPrivileges = true;
          };
        };
      })
    ]))

    # ── Virtual machines for the mesh market ──────────────────────────────
    # Host virtualisation needs KVM, tap devices and vhost-net on a box that
    # joins the mesh and has its VM host role on. Loaded only while that
    # condition holds, never on a box that does not host machines.
    (lib.mkIf (meshEnabled && config.lososInternal.vmHost) {
      boot.kernelModules = [
        "kvm-intel"
        "kvm-amd"
        "tun"
        "vhost_net"
      ];
    })
  ];
}
