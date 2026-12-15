# The box's language models: Ollama on loopback. `builder.model` writes
# code: widgets and the owner's own apps for the admin page's "Build with
# AI" tabs, and LosOS Reviewer's reviews. It defaults to Qwen 3.5 0.8B
# (`qwen3.5:0.8b`), the smallest vision Qwen this box's Ollama can run.
# `assistant.model` answers everything else, the apps' questions about a
# file or a message (backend/plugins/assistant), and defaults to Gemma 3
# 4B (`gemma3:4b`), the smallest vision Gemma 3. They are not the same
# model: each feature follows the handbook's own default, with a
# vision-capable counterpart where the named model was text-only.
# `tag.model` is the one LosOS Tag and the custom assistants ask
# (modules/tag.nix), through Ollama's OpenAI-compatible endpoint; it
# defaults to the builder's Qwen 3.5 0.8B, so the two share one download.
#
# lososd asks it over HTTP (backend/src/builder.rs and the assistant
# plugin), so the owner's description, the code being changed and the
# material shown to the AI never leave the box, and nothing costs anything.
# Ollama listens on 127.0.0.1 only; nginx does not forward it.
#
# The models are not in the store or on the installer medium: a few
# gigabytes would make the ISO much larger. `ollama-model-loader` pulls
# them once, in the background, the first time the box is online, and
# retries with a growing delay until it has them. They land under /var/lib,
# which is on /persist, so they are pulled once per box, not once per boot.
# Until then the tabs and the Ask AI buttons say the model is still
# downloading.
#
# Ollama runs on the processor. A box can still name an older text-only
# model (`qwen2.5-coder:1.5b`, `gemma3:1b`) or another vision model in
# `builder.model` / `assistant.model`, or ask over the
# network (`losos.tag.meshUrl`, the mesh's llama.cpp head). Ollama holds
# one at a time (`OLLAMA_MAX_LOADED_MODELS`); asking another unloads the
# first, which takes a few seconds, and each gives its memory back five
# minutes after its last use.
{ config, lib, ... }:

let
  cfg = config.losos.builder;
  assistant = config.losos.assistant;
  tag = config.losos.tag;
  ai = config.losos.ai;
  masterOff = !ai.disable;
  builderOn = masterOff && cfg.enable;
  assistantOn = masterOff && assistant.enable;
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
  # Review and issue breakdown share the builder's coder when that feature
  # is on, else the assistant's model already loaded for Office Ask AI.
  needsCoder = builderOn || reviewOn || issuesOn;
  needsAssistant = assistantOn || officeOn;
  needsOllama = needsCoder || needsAssistant || tagHere;
in
{
  config = lib.mkIf needsOllama {
    services.ollama = {
      enable = true;
      host = "127.0.0.1";
      inherit port;
      loadModels = lib.unique (
        lib.optional needsCoder cfg.model
        ++ lib.optional needsAssistant assistant.model
        ++ lib.optional tagHere tag.model
      );
      environmentVariables = {
        # One answer at a time, one model in memory: a mini PC shares its
        # memory with LosOS Cloud, the apps and the mesh.
        OLLAMA_NUM_PARALLEL = "1";
        OLLAMA_MAX_LOADED_MODELS = "1";
        OLLAMA_MAX_QUEUE = "4";
        # Without it Ollama asks ollama.com for its cloud models and for
        # recommendations, from a box that should talk to no one about this.
        OLLAMA_NO_CLOUD = "1";
      };
    };

    systemd.services.lososd.environment =
      lib.optionalAttrs builderOn {
        LOSOS_BUILDER_URL = url;
        LOSOS_BUILDER_MODEL = cfg.model;
        LOSOS_BUILDER_CONTEXT = toString cfg.contextTokens;
      }
      // lib.optionalAttrs needsAssistant {
        LOSOS_ASSISTANT_URL = url;
        LOSOS_ASSISTANT_MODEL = assistant.model;
        LOSOS_ASSISTANT_CONTEXT = toString assistant.contextTokens;
      };
  };
}
