# Models split across boxes, edge side (losos.edgeGateway.inference).
#
# Boxes lend memory (losos.inference.lend, modules/inference-lend.nix): each
# runs a llama.cpp RPC server on its own loopback, and its tunnel client
# carries it to this edge as the service `<appliance id>:llm`, which the
# registrar binds on 127.0.0.1 at a port of `portRange`. The registrar groups
# lending boxes until a model of the catalogue fits, and for each group runs
# one head: llama-server over the group's RPC ports, listening on a UNIX
# socket the registrar proxies buyers' requests to and counts tokens on.
#
# The registrar (root) drives the heads through systemd. For a group it
# writes /run/losos-llm-env/<group>.env:
#
#   LLM_MODEL=<the GGUF's store path>
#   LLM_RPC=127.0.0.1:<port>,127.0.0.1:<port>,...
#   LLM_SPLIT=<share>,<share>,...
#   LLM_CTX=<tokens>
#
# then starts losos-llm-head@<group>.service, which answers on
# /run/losos-llm-heads/<group>.sock, and stops it to dissolve the group. A
# head is never restarted by systemd: the registrar decides.
#
# The heads run as `losos-llm`, and an owner rule on loopback lets only that
# user connect to the RPC ports, so nothing else on the edge can drive a
# box's lending server through its tunnel.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  edge = config.losos.edgeGateway;
  cfg = edge.inference;

  # What the registrar reads (--inference-models): one object per model,
  # the file as its store path.
  catalogue = pkgs.writeText "inference-models.json" (
    builtins.toJSON (
      map (m: {
        inherit (m)
          id
          name
          needMiB
          context
          priceIn
          priceOut
          licence
          ;
        file = "${m.file}";
      }) cfg.models
    )
  );

  envDir = "/run/losos-llm-env";
  socketDir = "/run/losos-llm-heads";

  rangeSize = r: r.to - r.from + 1;
  tunnelRange =
    let
      bounds = map lib.toInt (lib.splitString "-" edge.tunnelPortRange);
    in
    {
      from = builtins.elemAt bounds 0;
      to = builtins.elemAt bounds 1;
    };

  # Only losos-llm (the heads) may open a connection to the RPC ports over
  # loopback; see the box's rule in modules/inference-lend.nix.
  rule = lib.concatStringsSep " " [
    "OUTPUT -o lo -p tcp -d 127.0.0.1"
    "--dport ${toString cfg.portRange.from}:${toString cfg.portRange.to}"
    "-m owner ! --uid-owner losos-llm"
    "-j REJECT --reject-with tcp-reset"
  ];

  ids = map (m: m.id) cfg.models;

  # A chat body is larger than the 256 KiB `register-buffer` allows
  # (modules/edge.nix): the prompt limit counts decoded text, and JSON can
  # write a byte as six. This router takes the one path ahead of `register`
  # (the longer rule wins) with the registrar's own cap, MAX_CHAT_BYTES in
  # edge/registrar/src/server/llm.rs, and keeps the per-client limit.
  registerDomain = "register.${edge.publicDomain}";
  chatYml = (pkgs.formats.yaml { }).generate "losos-register-llm-chat.yml" {
    http.middlewares.register-llm-chat-buffer.buffering.maxRequestBodyBytes = 8 * 256 * 1024;
    http.routers.register-llm-chat = {
      rule = "Host(`${registerDomain}`) && Path(`/market/llm/chat`)";
      service = "register";
      middlewares = [
        "register-per-client"
        "register-llm-chat-buffer"
      ];
      entryPoints = [ "websecure" ];
      tls = {
        certResolver = "le";
        domains = [ { main = registerDomain; } ];
      };
    };
  };
in
{
  config = lib.mkIf (edge.enable && cfg.enable) (
    let
      skypilotOn = edge.skypilot.enable or false;

      # Phase 1 Task 3: seed each catalogue model into a Longhorn volume so
      # SkyPilot serving jobs mount the model read-only (no runtime download).
      # PVCs and runtime seed Jobs are applied idempotently by rke2 manifests;
      # each Job copies the pinned Nix store GGUF into the volume on the edge.
      modelVolumeName = id: "llm-model-${id}";
      modelSeedJobName = id: "llm-seed-${id}";
      seedManifests = lib.concatStringsSep "\n---\n" (
        lib.concatMap (m: [
          (builtins.toJSON {
            apiVersion = "v1";
            kind = "PersistentVolumeClaim";
            metadata = {
              name = modelVolumeName m.id;
              namespace = "skypilot";
              labels = {
                "app.kubernetes.io/name" = "losos-llm-model";
                "losos.dev/model" = m.id;
              };
            };
            spec = {
              accessModes = [ "ReadWriteOnce" ];
              storageClassName = "longhorn";
              resources.requests.storage = "64Gi";
            };
          })
          (builtins.toJSON {
            apiVersion = "batch/v1";
            kind = "Job";
            metadata = {
              name = modelSeedJobName m.id;
              namespace = "skypilot";
              labels = {
                "app.kubernetes.io/name" = "losos-llm-seed";
                "losos.dev/model" = m.id;
              };
            };
            spec = {
              backoffLimit = 6;
              ttlSecondsAfterFinished = 3600;
              template = {
                metadata.labels = {
                  "app.kubernetes.io/name" = "losos-llm-seed";
                  "losos.dev/model" = m.id;
                };
                spec = {
                  restartPolicy = "OnFailure";
                  nodeSelector = {
                    "node-role.kubernetes.io/control-plane" = "true";
                  };
                  tolerations = [
                    {
                      key = "node-role.kubernetes.io/control-plane";
                      operator = "Exists";
                      effect = "NoSchedule";
                    }
                    {
                      key = "losos.dev/compute-window";
                      operator = "Exists";
                    }
                  ];
                  containers = [
                    {
                      name = "seed";
                      image = "busybox:1.36";
                      command = [
                        "sh"
                        "-ceu"
                        "test -s /dst/model.gguf || cp /src/model.gguf /dst/model.gguf"
                      ];
                      volumeMounts = [
                        {
                          name = "src";
                          mountPath = "/src/model.gguf";
                          subPath = builtins.baseNameOf "${m.file}";
                          readOnly = true;
                        }
                        {
                          name = "dst";
                          mountPath = "/dst";
                        }
                      ];
                    }
                  ];
                  volumes = [
                    {
                      name = "src";
                      hostPath = {
                        path = builtins.dirOf "${m.file}";
                        type = "Directory";
                      };
                    }
                    {
                      name = "dst";
                      persistentVolumeClaim.claimName = modelVolumeName m.id;
                    }
                  ];
                };
              };
            };
          })
        ]) cfg.models
      );
    in
    {
      assertions = [
        {
          # The registrar refuses --inference-models without a USDC market and
          # would not start at all, tunnels and registration included.
          assertion = edge.market.enable && edge.market.usdc.enable;
          message = "losos.edgeGateway.inference needs losos.edgeGateway.market.enable and losos.edgeGateway.market.usdc.enable: buyers pay for models in USDC.";
        }
        {
          assertion = cfg.portRange.from <= cfg.portRange.to;
          message = "losos.edgeGateway.inference.portRange: `from` is above `to`.";
        }
        {
          assertion = rangeSize cfg.portRange >= rangeSize tunnelRange;
          message = "losos.edgeGateway.inference.portRange holds ${toString (rangeSize cfg.portRange)} ports, fewer than the ${toString (rangeSize tunnelRange)} of losos.edgeGateway.tunnelPortRange: every box needs one.";
        }
        {
          assertion = cfg.portRange.to < tunnelRange.from || cfg.portRange.from > tunnelRange.to;
          message = "losos.edgeGateway.inference.portRange overlaps losos.edgeGateway.tunnelPortRange.";
        }
        {
          assertion = lib.length ids == lib.length (lib.unique ids);
          message = "losos.edgeGateway.inference.models: two models have the same id.";
        }
      ];

      environment.etc."losos/inference-models.json".source = catalogue;
      # The registrar reads the catalogue once, at start.
      systemd.services.losos-registrar.restartTriggers = [ catalogue ];

      # Model volume PVCs for SkyPilot serving jobs (idempotent, applied by rke2).
      environment.etc."rancher/rke2/server/manifests/losos-llm-model-volumes.yaml" = lib.mkIf (
        skypilotOn && cfg.models != [ ] && !(config.losos.ai.disable or false)
      ) { text = seedManifests; };

      users.users.losos-llm = {
        isSystemUser = true;
        group = "losos-llm";
        description = "Heads of models split across boxes";
      };
      users.groups.losos-llm = { };

      systemd.tmpfiles.rules = [
        "d ${envDir} 0755 root root - -"
        "d ${socketDir} 0750 losos-llm losos-llm - -"
        "L+ /etc/traefik/dynamic/register-llm-chat.yml - - - - ${chatYml}"
      ];

      networking.firewall = lib.mkIf config.networking.firewall.enable {
        extraCommands = ''
          iptables -w -D ${rule} 2>/dev/null || true
          iptables -w -I ${rule}
        '';
        extraStopCommands = ''
          iptables -w -D ${rule} 2>/dev/null || true
        '';
      };

      systemd.services."losos-llm-head@" = lib.mkIf (!skypilotOn) {
        description = "Head of a model split across boxes, group %i";
        after = [ "network.target" ];
        serviceConfig = {
          EnvironmentFile = "${envDir}/%i.env";
          # A socket left by a head that did not stop cleanly would make the
          # bind fail.
          ExecStartPre = "${pkgs.coreutils}/bin/rm -f ${socketDir}/%i.sock";
          ExecStart = lib.concatStringsSep " " [
            "${cfg.package}/bin/llama-server"
            "-m \${LLM_MODEL}"
            "--rpc \${LLM_RPC}"
            "-ngl 999"
            "-ts \${LLM_SPLIT}"
            "-c \${LLM_CTX}"
            "-np 1"
            "--no-webui"
            "--host ${socketDir}/%i.sock"
          ];
          ExecStopPost = "${pkgs.coreutils}/bin/rm -f ${socketDir}/%i.sock";
          Restart = "no";
          User = "losos-llm";
          Group = "losos-llm";
          ReadWritePaths = [ socketDir ];
          UMask = "0007";

          CapabilityBoundingSet = "";
          AmbientCapabilities = "";
          NoNewPrivileges = true;
          ProtectSystem = "strict";
          ProtectHome = true;
          PrivateTmp = true;
          PrivateDevices = true;
          PrivateIPC = true;
          ProtectProc = "invisible";
          ProtectKernelTunables = true;
          ProtectKernelModules = true;
          ProtectKernelLogs = true;
          ProtectControlGroups = true;
          ProtectClock = true;
          ProtectHostname = true;
          # TCP to the boxes' RPC ports on loopback, and its own socket.
          RestrictAddressFamilies = [
            "AF_INET"
            "AF_UNIX"
          ];
          IPAddressAllow = "localhost";
          IPAddressDeny = "any";
          RestrictNamespaces = true;
          RestrictRealtime = true;
          RestrictSUIDSGID = true;
          LockPersonality = true;
          MemoryDenyWriteExecute = true;
          RemoveIPC = true;
          SystemCallArchitectures = "native";
          SystemCallFilter = [
            "@system-service"
            "~@privileged"
          ];
          SystemCallErrorNumber = "EPERM";
        };
      };
    }
  );
}
