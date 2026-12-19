# The appliance's local Kubernetes cluster and its Docker Swarm mesh.
#
#   LOCAL  services.k3s, role = server, state in /var/lib/rancher/k3s, unit
#          k3s.service. Runs *this box's* `shared` apps from the catalogue
#          (modules/apps/) while the box shares and is in a mesh
#          (lososInternal.sharedSide). It has no off-box dependency.
#   MESH   Docker Swarm on the rootless daemons in modules/docker.nix. Joins
#          an edge's Swarm or starts one on the LAN with no edge at all.
#          Gated on losos.cluster.enable, off by default.
#
# The two layers stay separate: a mesh outage must never take the box's own
# services down, and modules/updates.nix reboots unconditionally at 00:07.
#
# The local cluster uses a native containerd (virtualisation.containerd) and
# is pointed at /run/containerd/containerd.sock with
# --container-runtime-endpoint, so k3s never creates /run/k3s or collides
# with anything else. Workload images are imported into the k8s.io namespace
# by losos-workload-images.service, and the pause image is set directly in
# the native containerd's CRI config.
#
# The Swarm mesh's radio is Docker's own ports (modules/docker.nix opens
# them): 2377/TCP for managers and 7946/TCP+UDP for gossip. An edge-connected
# box runs losos-mesh-join.service to fetch its worker token from the edge
# registrar and join at losos.cluster.serverAddr; a LAN-only Swarm uses
# lososd's /api/swarm routes and needs no edge, registrar or serverAddr check.
#
# The compute window still travels with the edge join (joinArgs) because the
# edge is what enforces it; the unit re-runs on changed arguments the same
# way it always did.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.cluster;

  # The LOCAL cluster exists to run this box's `shared` and `kindashared`
  # apps, which live in those accounts' data domains, so it runs exactly while
  # either side does: sharing on and the box in a mesh, or sharing with the
  # local gateways. The box's own cloud and Git run on the host.
  localEnabled = config.lososInternal.sharedSide || config.lososInternal.kindasharedSide;

  meshEnabled = cfg.enable;

  registrar = config.losos.edgeGateway.registrar.package;
  applianceId = config.losos.edgeGateway.applianceId;

  # A literal, never derived from losos.hostName: every appliance ships the
  # stock "losos", and this name is only ever seen by this box's own
  # single-node cluster, where a stable value is worth more than a unique one.
  # The MESH node name is the one that has to be unique (asserted below).
  localNodeName = "losos-local";

  # The local cluster's static-pod directory, and deliberately NOT k3s's own
  # /var/lib/rancher/k3s/agent/pod-manifests: a k3s data-dir wipe must not be
  # able to take the appliance's own workloads with it, and this way the path
  # is a losos-owned name.
  #
  # The flag is --kubelet-arg, not services.k3s.extraKubeletConfig.staticPodPath:
  # k3s always passes its own --pod-manifest-path, a command-line flag beats the
  # same setting in a KubeletConfiguration file, and the config-file spelling
  # would therefore be ignored without a word. --kubelet-arg entries override
  # k3s's own argsMap, so the flag wins.
  staticPodDir = "/var/lib/losos/k3s-static-pods";

  pauseImage = config.losos.workloads.pauseImage;

  # dockerTools derivations wired by modules/defaults.nix from nix/images.nix.
  # Filtered rather than assumed non-null so a stripped-down evaluation (a VM
  # test that only wants the cluster, a config that sets one of them to null)
  # still builds. Only the pause image gets an assertion, because without it no
  # pod on the box gets a sandbox at all.
  workloadImages = lib.filter (img: img != null) [
    pauseImage
  ];

  # How an image is spelled in a pod's `image:` field. A pod has to spell it
  # exactly so, because the pods
  # run with imagePullPolicy: Never — a ref the kubelet asks for and containerd
  # does not hold is not an error anyone sees, it is ImagePullBackOff forever.
  imageRef = img: "${img.imageName}:${img.imageTag}";

  # The native containerd's socket: the stock path for
  # virtualisation.containerd (its unit gets RuntimeDirectory = "containerd"),
  # and the one nixpkgs' own EXTERNAL_CONTAINERD.md example hands to k3s.
  localCriSocket = "/run/containerd/containerd.sock";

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
    # A box that ran Nextcloud or Forgejo as a pod still has their manifest
    # links. They go on every box, so a later local cluster never starts
    # them; Forgejo's would hold port 3000, where LosOS Repos listens.
    {
      systemd.tmpfiles.rules = [
        "r ${staticPodDir}/nextcloud.yaml"
        "r ${staticPodDir}/forgejo.yaml"
      ];
    }

    # ── LOCAL cluster: the apps of the box's shared side ────────────────────
    (lib.mkIf localEnabled {
      assertions = [
        {
          assertion = pauseImage != null;
          message = ''
            losos.workloads.pauseImage is null but the local cluster
            runs. Without it the native containerd keeps its own
            default sandbox image (a registry.k8s.io/pause reference), which
            this box neither preloads nor can fetch — every pod would fail to
            create a sandbox, and the failure surfaces as pods that never
            start rather than as anything naming the pause image. It is wired
            by modules/defaults.nix from nix/images.nix.
          '';
        }
      ];

      # ── The LOCAL cluster's container runtime ────────────────────────────
      # Native, not k3s's embedded one, because k3s is pointed at this
      # socket and never creates its own containerd holds /run/k3s/containerd/containerd.sock and two of them
      # cannot share it. See the containerd row in this file's header for the
      # evidence and for why the reverse arrangement is worse.
      virtualisation.containerd = {
        enable = true;

        # Everything below is spelled under "io.containerd.grpc.v1.cri"
        # because the NixOS module pins `version = 2` in the config it
        # generates, and containerd 2.x migrates that plugin's keys forward on
        # load. Writing the 3.x spellings (io.containerd.cri.v1.images and
        # friends) into a version-2 config would be ignored — silently, since
        # an unknown key is not an error. If the module ever moves to version
        # 3, these keys move with it, and nothing will say so: the symptom is
        # pods that never get a sandbox.
        settings.plugins."io.containerd.grpc.v1.cri" = {
          # An empty, unwritable store path, and deliberately NOT the default
          # /etc/cni/net.d. That directory belongs to the MESH agent's canal
          # (see the /etc/cni/net.d row in the header): pointed at it, this
          # cluster's containerd would load the mesh's CNI config on any box
          # that has joined, and the two instances would quietly share a pod
          # network. Every pod here is hostNetwork, so CNI is never invoked for
          # them and finding nothing is the intended outcome — the kubelet
          # reporting NetworkReady=false is this cluster's documented steady
          # state, not a fault.
          cni.conf_dir = "${pkgs.emptyDirectory}";
        }
        # k3s's --pause-image is inert once k3s is no longer the thing writing
        # containerd's config, so the sandbox image has to be set here or
        # containerd keeps its compiled-in registry.k8s.io/pause default and
        # tries to fetch it from a registry this appliance cannot reach.
        # optionalAttrs rather than lib.mkIf: the assertion above is what turns
        # a null pause image into a readable eval failure, and this must not
        # evaluate imageRef on the way there.
        // lib.optionalAttrs (pauseImage != null) {
          sandbox_image = imageRef pauseImage;
        };
      };

      # ── Preloading the workload images ──────────────────────────────────
      # services.k3s.images is not usable here: it symlinks tarballs into
      # /var/lib/rancher/k3s/agent/images, which only the EMBEDDED containerd's
      # airgap importer ever reads, and there is no embedded containerd on this
      # box. So the same tarballs are imported by hand.
      #
      # The namespace is the whole trick. containerd namespaces are hard
      # partitions of the image store, and the CRI plugin — hence the kubelet,
      # hence these pods — only ever looks in "k8s.io". Import into the default
      # "default" namespace and `ctr images ls` shows the image sitting right
      # there while every pod stays in ImagePullBackOff, because
      # imagePullPolicy: Never gives the kubelet no way to go and find it.
      # There is no error message anywhere that names the namespace.
      #
      # Ordering and gating, deliberately:
      #   after/requires containerd.service   ctr is a client; without the
      #                                       daemon it has nothing to talk to.
      #   before k3s.service                  the kubelet must not reach a pod
      #                                       sandbox before the pause image
      #                                       exists.
      # k3s Requires this unit (below) rather than merely Wants it: a missing image is
      # otherwise an invisible failure — no crash loop, no failed unit, just
      # pods that never start — whereas a failed dependency names the cause
      # once, in order, in the journal of a box with no shell.
      #
      # No Restart=: every input is a local store path, so a failure here is
      # deterministic and retrying it changes nothing.
      #
      # The store paths are baked into the script, so adding, dropping or
      # rebuilding an image changes the unit file and switch-to-configuration
      # restarts it on the next `nixos-rebuild switch` — the same mechanism
      # losos-mesh-join relies on, and the reason there is no ConditionX here
      # either.
      systemd.services.losos-workload-images = {
        description = "losos workload images — import the local cluster's OCI images into containerd";
        wantedBy = [ "multi-user.target" ];
        after = [ "containerd.service" ];
        requires = [ "containerd.service" ];
        before = [ "k3s.service" ];

        path = [
          pkgs.containerd # ctr
          pkgs.gnugrep
        ];

        # The loop body, once, so the reasons live here rather than three times
        # over in the rendered script:
        #
        #   grep -Fxq   the ref is matched whole and literally. A substring
        #               match would let losos.local/forgejo:<old tag> satisfy
        #               the test for a new one, and the box would go on running
        #               the previous image with nothing to suggest why. This is
        #               also what makes the unit idempotent and cheap: on every
        #               boot after the first, all three refs are already there
        #               and nothing is decompressed.
        #   .tar.zst    no decompression flag is needed. containerd sniffs the
        #               zstd magic in DetectCompression exactly as it sniffs
        #               gzip; nix/images.nix chose zstd because the mini-PC
        #               is the machine doing the decompressing.
        #   import      unpacks into the snapshotter unless --no-unpack is
        #               passed. That default is load-bearing, not incidental:
        #               an image present in the content store but never
        #               unpacked fails at container create, long after the step
        #               that would have explained it.
        script = ''
          set -eu

          ${lib.concatMapStrings (img: ''
            if ctr --address ${localCriSocket} --namespace k8s.io images ls -q \
              | grep -Fxq ${lib.escapeShellArg (imageRef img)}; then
              echo "workload images: ${imageRef img} already imported"
            else
              echo "workload images: importing ${imageRef img}"
              ctr --address ${localCriSocket} --namespace k8s.io images import ${img}
            fi
          '') workloadImages}
        '';

        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
      };

      services.k3s = {
        enable = true;
        role = "server";
        package = cfg.k3s.package;
        nodeName = localNodeName;

        # Every one of these is a *server-only* flag. That is fine here — this
        # is a server — but the same list handed to an agent is a hard error on
        # an unknown flag and a unit that crash-loops forever on a box with no
        # shell. A k3s agent must not receive these server-only flags.
        #
        # traefik/servicelb: nginx is the single front door and holds the only
        #   public port; a second ingress and a LoadBalancer implementation
        #   would both want to bind one.
        # metrics-server: nothing consumes it and it is not free on a mini-PC.
        # local-storage: the workloads hostPath-mount their state directly out
        #   of the persisted /var, so there is no PVC to provision.
        # coredns: without a CNI it would sit Pending for the life of the
        #   cluster. The workload pods use dnsPolicy: Default and resolve
        #   through the host's /etc/resolv.conf instead.
        disable = [
          "traefik"
          "servicelb"
          "metrics-server"
          "local-storage"
          "coredns"
        ];

        # `images` is deliberately NOT set. The generator would symlink the
        # tarballs into /var/lib/rancher/k3s/agent/images, which only the
        # embedded containerd's airgap importer reads — and there is no
        # embedded containerd here. losos-workload-images.service above does
        # the job instead. The images themselves are still substituted from
        # this project's own Nix binary cache; an image cannot be rebuilt at 03:00 on a mini-PC with a tmpfs root, and nothing is
        # ever fetched from a container registry either way.

        extraFlags = [
          # The flag that makes all of the above true: k3s only starts its own
          # containerd when this is empty. With it set, k3s never creates
          # /run/k3s, and only the native containerd uses that socket path.
          "--container-runtime-endpoint=unix://${localCriSocket}"
          # No CNI, no pod network, no kube-proxy: every pod in this cluster is
          # hostNetwork, so there is nothing to route and nothing to overlay.
          # The cost is that the kubelet reports NetworkReady=false and the node
          # is legitimately NotReady for the life of the cluster — which is why
          # the workloads are static pods, created by the kubelet straight off
          # disk with no scheduler in the path. Anything converted to a
          # Deployment later must tolerate node.kubernetes.io/not-ready
          # (NoSchedule *and* NoExecute) or it will sit Pending forever.
          "--flannel-backend=none"
          "--disable-network-policy"
          "--disable-kube-proxy"
          "--disable-cloud-controller"
          "--disable-helm-controller"
          "--kubelet-arg=pod-manifest-path=${staticPodDir}"
        ];

        # --pause-image is deliberately absent. It is still a valid k3s flag,
        # which is exactly why leaving it here would be worse than useless: it
        # would read as the thing that selects the sandbox image while doing
        # nothing at all. k3s only ever used it to template the EMBEDDED
        # containerd's config.toml and to fill kubelet's
        # --pod-infra-container-image, and Kubernetes removed that kubelet flag.
        # The sandbox image is set on the native containerd above.
      };

      # The runtime this cluster depends on, and the images it depends on
      # having been imported. Requires, not Wants, for both — see the comment
      # on losos-workload-images above for the argument.
      #
      # The known cost, so it is not rediscovered as a bug: Requires propagates
      # STOP, so `nixos-rebuild switch` restarting either of these bounces
      # k3s.service with them. For containerd that is unavoidable and correct —
      # the CRI went away underneath the kubelet. For the image import it means
      # a changed workload image restarts the cluster as well as the pod. That
      # is rare (an image changes only when this flake's own image derivation
      # does) and the alternative, Wants, buys a quiet ImagePullBackOff instead.
      # The shared data domain must be fully unlocked or fully locked before
      # any pod can see it, never half-way through (modules/fscrypt.nix): the
      # `shared` apps' claims are folders in it.
      systemd.services.k3s = {
        after = [
          "containerd.service"
          "losos-workload-images.service"
          "losos-fscrypt-shared.service"
          "losos-fscrypt-kindashared.service"
        ];
        requires = [
          "containerd.service"
          "losos-workload-images.service"
        ];
      };

      # The static-pod directory the kubelet is pointed at. Nothing ships a
      # static pod today, but the flag stays so a later one needs no change
      # to the cluster's arguments.
      systemd.tmpfiles.rules = [ "d ${staticPodDir} 0755 root root -" ];
    })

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
