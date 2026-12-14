# SkyPilot on the edge (losos.edgeGateway.skypilot).
#
# The edge runs the SkyPilot API server against its own rke2 cluster, so AI
# jobs (model serving, fine-tuning, batch) can be scheduled over the boxes
# that join the mesh. The server is nixpkgs' SkyPilot with its Kubernetes
# extra, run as a systemd unit on loopback at `cfg.port`; the registrar is
# its only client (`--skypilot-api`, modules/edge.nix), so the port is not
# opened in the firewall: the API server has no sign-in of its own here.
#
# The server reaches the cluster through a copy of rke2's kubeconfig in its
# state directory, made fresh on every start. That is the cluster's admin
# credential; narrowing it to a service account that can only touch the
# `skypilot` and `skypilot-jobs` namespaces is a later step.
#
# The `skypilot` namespace is made here: the model volumes and their seed
# Jobs (modules/edge-inference.nix) live in it, and serving tasks run there.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.edgeGateway.skypilot;

  # The AI master switch (PR #1215, `losos.ai.disable`, on by default):
  # while AI is disabled nothing AI may start. `or false` keeps evaluating
  # in a tree without the option.
  aiDisabled = config.losos.ai.disable or false;

  # SkyPilot and the Kubernetes client it schedules through, in one
  # interpreter, so `python -m sky.server.server` takes the port we give it
  # (`sky api start` always listens on 46580).
  python = pkgs.python3.withPackages (
    ps:
    [
      ps.toPythonModule
      pkgs.skypilot
    ]
    ++ pkgs.skypilot.optional-dependencies.kubernetes
  );

  stateDir = "/var/lib/losos-skypilot";

  # Kubernetes only: no cloud credentials live on the edge, and SkyPilot must
  # not go looking for any.
  skyConfig = pkgs.writeText "skypilot-config.yaml" (
    builtins.toJSON {
      allowed_clouds = [ "kubernetes" ];
    }
  );
in
{
  config = lib.mkIf (config.losos.edgeGateway.enable && cfg.enable && !aiDisabled) {
    assertions = [
      {
        assertion = config.losos.edgeGateway.cluster.enable;
        message = "losos.edgeGateway.skypilot needs losos.edgeGateway.cluster.enable: the API server schedules on this edge's rke2 cluster.";
      }
    ];

    environment.etc."rancher/rke2/server/manifests/skypilot-namespace.yaml".text = builtins.toJSON {
      apiVersion = "v1";
      kind = "Namespace";
      metadata = {
        name = "skypilot";
        labels."losos.dev/scheduler" = "edge";
      };
    };

    users.users.losos-skypilot = {
      isSystemUser = true;
      group = "losos-skypilot";
      home = stateDir;
      description = "SkyPilot API server";
    };
    users.groups.losos-skypilot = { };

    systemd.services.losos-skypilot-api = {
      description = "SkyPilot API server on the edge's rke2 cluster (loopback)";
      wantedBy = [ "multi-user.target" ];
      after = [
        "network-online.target"
        "rke2-server.service"
      ];
      wants = [ "network-online.target" ];
      path = [
        pkgs.kubectl
        pkgs.openssh
        pkgs.rsync
      ];
      environment = {
        HOME = stateDir;
        KUBECONFIG = "${stateDir}/kubeconfig";
        # No phoning home from the edge.
        SKYPILOT_DISABLE_USAGE_COLLECTION = "1";
      };
      serviceConfig = {
        User = "losos-skypilot";
        Group = "losos-skypilot";
        StateDirectory = "losos-skypilot";
        StateDirectoryMode = "0700";
        # As root (`+`): rke2's kubeconfig is root's alone. Waits for it, so
        # the unit does not fail on a first boot before rke2 has written it.
        ExecStartPre = [
          "+${pkgs.writeShellScript "losos-skypilot-prepare" ''
            set -eu
            for _ in $(seq 1 120); do
              [ -s /etc/rancher/rke2/rke2.yaml ] && break
              sleep 5
            done
            install -m 0600 -o losos-skypilot -g losos-skypilot /etc/rancher/rke2/rke2.yaml ${stateDir}/kubeconfig
            kubectl --kubeconfig ${stateDir}/kubeconfig config set-context --current --namespace=skypilot
            chown losos-skypilot:losos-skypilot ${stateDir}/kubeconfig
            chmod 0600 ${stateDir}/kubeconfig
            install -d -m 0700 -o losos-skypilot -g losos-skypilot ${stateDir}/.sky
            install -m 0600 -o losos-skypilot -g losos-skypilot ${skyConfig} ${stateDir}/.sky/config.yaml
          ''}"
        ];
        ExecStart = "${python}/bin/python -m sky.server.server --deploy --host 127.0.0.1 --port ${toString cfg.port}";
        TimeoutStartSec = 900;
        Restart = "always";
        RestartSec = 10;
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        RestrictNamespaces = true;
        LockPersonality = true;
      };
    };

    # Phase 4: fenced namespace/policies for rented compute jobs (non-root,
    # no host mounts/devices, capped). Admission details are enforced by the
    # SkyPilot job spec and cluster policy; this manifest provides the baseline
    # namespace and resource quota hooks.
    environment.etc."rancher/rke2/server/manifests/skypilot-fenced-jobs.yaml".text =
      lib.concatStringsSep "\n---\n"
        [
          (builtins.toJSON {
            apiVersion = "v1";
            kind = "Namespace";
            metadata = {
              name = "skypilot-jobs";
              labels = {
                "pod-security.kubernetes.io/enforce" = "baseline";
                "pod-security.kubernetes.io/warn" = "restricted";
                "losos.dev/fenced" = "true";
              };
            };
          })
          (builtins.toJSON {
            apiVersion = "v1";
            kind = "ResourceQuota";
            metadata = {
              name = "skypilot-jobs-default";
              namespace = "skypilot-jobs";
            };
            spec.hard = {
              "pods" = "100";
              "requests.cpu" = "256";
              "requests.memory" = "512Gi";
              "limits.cpu" = "256";
              "limits.memory" = "512Gi";
            };
          })
          (builtins.toJSON {
            apiVersion = "v1";
            kind = "LimitRange";
            metadata = {
              name = "skypilot-jobs-default";
              namespace = "skypilot-jobs";
            };
            spec.limits = [
              {
                type = "Container";
                defaultRequest = {
                  cpu = "500m";
                  memory = "512Mi";
                };
                default = {
                  cpu = "2";
                  memory = "2Gi";
                };
              }
            ];
          })
        ];

    # Phase 4: allow-listed rentable images (consumed by registrar/admission).
    environment.etc."losos/skypilot-rentable-images.json" = lib.mkIf (cfg.rentableImages != [ ]) {
      text = builtins.toJSON {
        inherit (cfg) computePricePerCpuHour computePricePerMibHour;
        images = cfg.rentableImages;
      };
    };
  };
}
