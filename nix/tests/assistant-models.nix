# nixos-test-vms config for the box's one language model on the smallest
# box LosOS runs on: 4 GiB of memory and two processor cores, with lososd,
# LosOS Login and LosOS Cloud running beside it.
#
# Every AI feature asks the same model (`ai.model`; on `auto` the box picks
# Qwen 3.5 0.8B under 8 GiB) through the same Ollama with the same window. This boots the
# real Ollama of modules/builder.nix with that default model, seeded from
# the store because the VM has no network (the blobs are fetched by digest
# from Ollama's registry, so a hash pins each one), and checks that
#
#   * the assistant plugin, the builder and LosOS Tag are handed the one
#     model and the one window, picked by memory, and a 4 GiB box gets 0.8B;
#   * Ollama keeps it loaded and reports the tool calling Tag relies on;
#   * a question through /api/assistant is answered by it without
#     reasoning first (`ai.thinking` off here) and without repeating itself;
#   * a Build with AI shaped request afterwards does not load the model
#     again, and the box never runs out of memory.
#
# The memory seen while it answers is written to memory.json in the test's
# output. Under TCG the model is slow, so the material and the questions
# are short and the test gets three hours.
{ pkgs }:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };

  model = "qwen3.5:0.8b";

  blob =
    repo: hex:
    pkgs.fetchurl {
      name = "ollama-blob-${hex}";
      url = "https://registry.ollama.ai/v2/library/${repo}/blobs/sha256:${hex}";
      sha256 = hex;
    };

  # Each model as `ollama pull` leaves it: a manifest naming its blobs.
  models = {
    "qwen3.5/0.8b" = {
      repo = "qwen3.5";
      config = {
        hex = "1226d1a5284ac9844d3cac42321227d361d4417af63515132495e5afaf9c2462";
        size = 234;
      };
      runner = "llamacpp";
      layers = [
        {
          type = "projector";
          hex = "5ba2eb9bf28c5b5ff7a705f07bd9269f0f2dbd6cb2b4c46d5f98ed8d15d18883";
          size = 207346304;
        }
        {
          type = "model";
          hex = "889ea3b9143cdc32146c7d530ce5f3d452ec18069086f6f4167ce9ae72a9691f";
          size = 811843520;
        }
        {
          type = "draft";
          hex = "b0108ebdcf5adea94899909c0cd6c12565f079f819991e68e464cb2e69a5d93d";
          size = 302867776;
        }
        {
          type = "template";
          hex = "b507b9c2f6ca642bffcd06665ea7c91f235fd32daeefdf875a0f938db05fb315";
          size = 13;
        }
        {
          type = "license";
          hex = "50cbab8a892c5f2993b8c7351a99182507472def3b1374558308605d99b86b32";
          size = 11343;
        }
        {
          type = "params";
          hex = "3cfce0087eaaa51070eb51ea44b80e6ccfb89d08ce58f4aeb0e48261aa9da329";
          size = 87;
        }
      ];
    };
  };

  manifest =
    m:
    pkgs.writeText "manifest.json" (
      builtins.toJSON (
        {
          schemaVersion = 2;
          mediaType = "application/vnd.docker.distribution.manifest.v2+json";
          config = {
            mediaType = "application/vnd.docker.container.image.v1+json";
            digest = "sha256:${m.config.hex}";
            inherit (m.config) size;
          };
          layers = map (l: {
            mediaType = "application/vnd.ollama.image.${l.type}";
            digest = "sha256:${l.hex}";
            inherit (l) size;
          }) m.layers;
        }
        // lib.optionalAttrs (m.runner != null) {
          inherit (m) runner;
          format = "gguf";
        }
      )
    );

  modelsDir = "/var/lib/losos-test-models";
  # The models directory, its files linked from the store.
  seed = lib.concatLists (
    lib.mapAttrsToList (
      path: m:
      [ "L+ ${modelsDir}/manifests/registry.ollama.ai/library/${path} - - - - ${manifest m}" ]
      ++ map (b: "L+ ${modelsDir}/blobs/sha256-${b.hex} - - - - ${blob m.repo b.hex}") (
        [ m.config ] ++ m.layers
      )
    ) models
  );

  # What memory looks like while the models answer, every two seconds.
  sampler = pkgs.writeShellScript "memory-sampler" ''
    while true; do
      avail=$(${pkgs.gawk}/bin/awk '/^MemAvailable:/ { print $2 }' /proc/meminfo)
      rss=0
      for p in $(${pkgs.procps}/bin/pgrep -f llama-server || true); do
        r=$(${pkgs.gawk}/bin/awk '/^VmRSS:/ { print $2 }' /proc/$p/status 2>/dev/null || echo 0)
        rss=$((rss + ''${r:-0}))
      done
      echo "$(date +%s) $avail $rss $(${pkgs.procps}/bin/pgrep -fc llama-server || true)" >> /run/memory-samples
      sleep 2
    done
  '';
in

pkgs.testers.nixosTest {
  name = "losos-assistant-models";
  # Answers on emulated cores; see the note at the top.
  globalTimeout = 10800;

  nodes.box = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/containers.nix
      ../../modules/tls.nix
      ../../modules/daemon.nix
      ../../modules/identity.nix
      ../../modules/cloud.nix
      ../../modules/builder.nix
      ../../modules/tag.nix
    ];
    networking.hostName = "mattbox";
    losos = {
      hostName = "mattbox";
      backend.package = lososPkgs.losos-ctl;
      backend.plugins = lososPkgs.losos-plugins;
      # No browser here: an empty page in place of the admin UI.
      admin.ui = pkgs.runCommand "no-admin-ui" { } "mkdir $out; touch $out/index.html";
      cloud.enable = true;
      forgejo.enable = false;
      # A new box has the master switch on and these features off.
      ai.disable = false;
      ai.thinking = false;
      builder.enable = true;
      tag.enable = true;
      # ai.model and ai.contextTokens stay at their defaults: on 4 GiB,
      # `auto` picks the small model, the one seeded here.
    };

    services.ollama.modelsDir = modelsDir;
    systemd.tmpfiles.rules = [
      "d ${modelsDir} 0755 root root -"
      "d ${modelsDir}/blobs 0755 root root -"
    ]
    ++ seed;
    # No network to pull from: the models are seeded above.
    systemd.services.losos-ai-model-pull.wantedBy = lib.mkForce [ ];
    systemd.services.ollama.environment.OLLAMA_NOPRUNE = "1";

    systemd.services.memory-sampler.serviceConfig.ExecStart = sampler;

    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
    ];
    virtualisation = {
      memorySize = 4096;
      cores = 2;
      diskSize = 4096;
      # AVX2 for llama.cpp; TCG emulates it.
      qemu.options = [ "-cpu max" ];
    };
  };

  testScript =
    { nodes, ... }:
    ''
      MODEL = "${model}"
      CONTEXT = "${toString nodes.box.losos.ai.contextTokens}"
    ''
    + builtins.readFile ./assistant-models.py;
}
