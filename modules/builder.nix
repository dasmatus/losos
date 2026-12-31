# The box's language model: one Ollama on loopback, one model.
#
# Every AI feature asks the same model, `ai.model` (lososInternal.ai.model;
# on `auto` picked by memory at boot), with the same context window, so Ollama loads
# it once and never swaps it for another or reloads it for a different
# window. Build with AI and LosOS Reviewer write code with it, Ask AI and
# the apps' assistants answer with it (backend/plugins/assistant, anchor),
# and LosOS Tag and the custom assistants call tools with it through
# Ollama's OpenAI-compatible endpoint (modules/tag.nix).
#
# lososd asks it over HTTP, so the owner's description, the code being
# changed and the material shown to the AI never leave the box, and nothing
# costs anything. Ollama listens on 127.0.0.1 only; nginx does not forward it.
#
# The model is not in the store or on the installer medium.
# `losos-ai-model` writes the name to /run/losos/ai-model.env and
# `losos-ai-model-pull` pulls it once the box is online (its timer tries
# again every 5 minutes) into /var/lib (on /persist). Until then the pages
# say it is downloading.
#
# Once loaded it stays loaded for an hour after the last ask
# (`OLLAMA_KEEP_ALIVE=1h`): 0.9 or 2.1 GB for the two `auto` picks. Loading
# it again for each ask cost several seconds on a two-core box; holding it
# for good would keep that memory from Cloud, Chat and the apps on a 4 GiB
# box that has not asked anything all day.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  ai = config.losos.ai;
  model = config.lososInternal.ai.model;
  # `ai.model = "auto"` (the default) picks by the memory the box has, at
  # boot: an 8 GiB box reports a little under 8 GiB once firmware and the
  # kernel keep theirs, so 7 GiB is the line. Set a name to pin one.
  sizes = {
    small = "qwen3.5:0.8b";
    large = "qwen3.5:2b-q4_K_M";
    largeFromKiB = 7 * 1024 * 1024;
  };
  # Every unit that asks the model reads it from here.
  modelFile = "/run/losos/ai-model.env";
  pick = pkgs.writeShellScript "losos-ai-model" ''
    set -eu
    meminfo=''${1:-/proc/meminfo}
    out=''${2:-${modelFile}}
    want=${lib.escapeShellArg model}
    if [ "$want" = auto ]; then
      kib=$(${pkgs.gawk}/bin/awk '/^MemTotal:/ { print $2 }' "$meminfo" || true)
      if [ "''${kib:-0}" -ge ${toString sizes.largeFromKiB} ]; then
        want=${sizes.large}
      else
        want=${sizes.small}
      fi
    fi
    mkdir -p "$(dirname "$out")"
    {
      echo "LOSOS_AI_MODEL=$want"
      for feature in BUILDER ASSISTANT TAG REVIEWER; do
        echo "LOSOS_''${feature}_MODEL=$want"
      done
    } > "$out.tmp"
    mv "$out.tmp" "$out"
  '';
  context = config.lososInternal.ai.contextTokens;
  tag = config.losos.tag;
  masterOff = !ai.disable;
  builderOn = masterOff && config.losos.builder.enable;
  assistantOn = masterOff && config.losos.assistant.enable;
  officeOn = masterOff && ai.office.enable;
  tagOn = config.lososInternal.tag;
  reviewOn = masterOff && ai.review.enable;
  issuesOn = masterOff && ai.issues.enable;
  port = 11434;
  url = "http://127.0.0.1:${toString port}";
  # The tag asks this Ollama unless `tag.url` names another loopback
  # server, which then serves (and fetches) its own models.
  tagHere =
    tagOn
    && lib.elem (lib.removeSuffix "/" tag.url) [
      url
      "http://localhost:${toString port}"
    ];
  needsAssistant = assistantOn || officeOn;
  needsOllama = builderOn || reviewOn || issuesOn || needsAssistant || tagHere;
in
{
  config = lib.mkIf needsOllama {
    services.ollama = {
      enable = true;
      host = "127.0.0.1";
      inherit port;
      environmentVariables = {
        # One answer at a time, one model in memory: a mini PC shares its
        # memory with LosOS Cloud, the apps and the mesh.
        OLLAMA_NUM_PARALLEL = "1";
        OLLAMA_MAX_LOADED_MODELS = "1";
        OLLAMA_MAX_QUEUE = "4";
        # The one model stays loaded for an hour; see the header.
        OLLAMA_KEEP_ALIVE = "1h";
        # The window a request that names none gets (the Tag's OpenAI
        # endpoint sends none), the same one the other features send.
        OLLAMA_CONTEXT_LENGTH = toString context;
        # Without it Ollama asks ollama.com for its cloud models and for
        # recommendations, from a box that should talk to no one about this.
        OLLAMA_NO_CLOUD = "1";
      };
    };

    # Which model this box runs, written before anything asks it.
    systemd.services.losos-ai-model = {
      description = "Pick the box's language model";
      wantedBy = [ "multi-user.target" ];
      before = [
        "ollama.service"
        "lososd.service"
        "losos-repos.service"
      ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = pick;
      };
    };

    # Pulls the picked model once the box is online, in place of nixpkgs'
    # loader, which needs the name at build time. Offline it warns and the
    # timer tries again: a failed unit would fail every rebuild's switch.
    systemd.services.losos-ai-model-pull = {
      description = "Pull the box's language model";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [
        "ollama.service"
        "losos-ai-model.service"
        "network-online.target"
      ];
      requires = [
        "ollama.service"
        "losos-ai-model.service"
      ];
      # The client panics without HOME unless it is told the models' folder.
      environment = {
        OLLAMA_HOST = "127.0.0.1:${toString port}";
        OLLAMA_MODELS = config.services.ollama.models;
      };
      serviceConfig = {
        Type = "oneshot";
        EnvironmentFile = modelFile;
      };
      script = ''
        ollama=${config.services.ollama.package}/bin/ollama
        "$ollama" show "$LOSOS_AI_MODEL" > /dev/null 2>&1 && exit 0
        "$ollama" pull "$LOSOS_AI_MODEL" && exit 0
        echo "<4>could not pull $LOSOS_AI_MODEL; trying again in 5 minutes"
      '';
    };
    systemd.timers.losos-ai-model-pull = {
      wantedBy = [ "timers.target" ];
      timerConfig.OnUnitInactiveSec = "5min";
    };

    # Wanted, never required, and the file optional: a picker that fails
    # must not keep lososd (the box's only way in) or LosOS Repos down.
    # Without the file each feature keeps the name its own unit sets.
    systemd.services.lososd = {
      after = [ "losos-ai-model.service" ];
      wants = [ "losos-ai-model.service" ];
      serviceConfig.EnvironmentFile = "-${modelFile}";
      environment =
        lib.optionalAttrs builderOn {
          LOSOS_BUILDER_URL = url;
          LOSOS_BUILDER_CONTEXT = toString context;
        }
        // lib.optionalAttrs needsAssistant {
          LOSOS_ASSISTANT_URL = url;
          LOSOS_ASSISTANT_CONTEXT = toString context;
          LOSOS_ASSISTANT_THINKING = if ai.thinking then "1" else "0";
        }
        # What Ask AI and LosOS Tag read of the box's handbook.
        // lib.optionalAttrs (config.losos.admin.handbook != null) {
          LOSOS_HANDBOOK_PASSAGES = "${config.losos.admin.handbook}/passages";
        };
    };

    systemd.services.losos-repos = lib.mkIf config.losos.git.enable {
      after = [ "losos-ai-model.service" ];
      wants = [ "losos-ai-model.service" ];
      serviceConfig.EnvironmentFile = "-${modelFile}";
    };

    # The picker, for nix/tests/assistant-models.nix to try on any memory.
    environment.systemPackages = [
      (pkgs.runCommand "losos-ai-model" { } "mkdir -p $out/bin; ln -s ${pick} $out/bin/losos-ai-model")
    ];
  };
}
