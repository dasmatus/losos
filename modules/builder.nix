# The box's language model: one Ollama on loopback, one model.
#
# Every AI feature asks the same model, `ai.model` (lososInternal.ai.model,
# Qwen 3.5 0.8B by default), with the same context window, so Ollama loads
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
# The model is not in the store or on the installer medium. `ollama-model-
# loader` pulls it once, in the background, the first time the box is
# online, into /var/lib (on /persist), so it is pulled once per box. Until
# then the pages say the model is still downloading.
#
# Once loaded it stays loaded (`OLLAMA_KEEP_ALIVE=-1`): about 1 GB for the
# default model, and only while an AI feature is on. Loading it again for
# each ask cost several seconds on a two-core box, and the first ask after
# a quiet hour should not be the slow one.
{ config, lib, ... }:

let
  ai = config.losos.ai;
  model = config.lososInternal.ai.model;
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
      loadModels = [ model ];
      environmentVariables = {
        # One answer at a time, one model in memory: a mini PC shares its
        # memory with LosOS Cloud, the apps and the mesh.
        OLLAMA_NUM_PARALLEL = "1";
        OLLAMA_MAX_LOADED_MODELS = "1";
        OLLAMA_MAX_QUEUE = "4";
        # The one model stays loaded; see the header.
        OLLAMA_KEEP_ALIVE = "-1";
        # The window a request that names none gets (the Tag's OpenAI
        # endpoint sends none), the same one the other features send.
        OLLAMA_CONTEXT_LENGTH = toString context;
        # Without it Ollama asks ollama.com for its cloud models and for
        # recommendations, from a box that should talk to no one about this.
        OLLAMA_NO_CLOUD = "1";
      };
    };

    systemd.services.lososd.environment =
      lib.optionalAttrs builderOn {
        LOSOS_BUILDER_URL = url;
        LOSOS_BUILDER_MODEL = model;
        LOSOS_BUILDER_CONTEXT = toString context;
      }
      // lib.optionalAttrs needsAssistant {
        LOSOS_ASSISTANT_URL = url;
        LOSOS_ASSISTANT_MODEL = model;
        LOSOS_ASSISTANT_CONTEXT = toString context;
      };
  };
}
