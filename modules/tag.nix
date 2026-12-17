# LosOS Tag: the assistant people tag in LosOS Chat, and the model it
# and the custom assistants ask.
#
# `tag.enable` turns the tag on: the ask queue and the rooms' listener in
# lososd (`backend/src/tag.rs`). The call agent (`calls.agent.enable`)
# turns it on too, since every question said in a call is a Tag ask
# (`lososInternal.tag`). Every ask runs on the box's own model:
# the OpenAI-compatible endpoint at `tag.url`, by default the Ollama that
# `modules/builder.nix` starts on loopback whenever the tag is on, and
# which pulls the box's one model (`ai.model`, picked by memory by default,
# the same model every AI feature asks) the first time the box is online.
# A model an assistant names of its own is pulled on its first ask. When the box
# cannot answer and the network has a model group, the mesh's llama.cpp
# head (`tag.meshUrl`) answers instead.
{
  config,
  lib,
  ...
}:

let
  cfg = config.losos.tag;
  inherit (config.lososInternal.ai) model;
in
{
  config = lib.mkIf config.lososInternal.tag {
    systemd.services.lososd = {
      # The model lives in the box's Ollama when `tag.url` is its default.
      wants = [ "ollama.service" ];
      after = [ "ollama.service" ];
      environment = {
        # The tag's own flag: set only when the box carries it.
        LOSOS_TAG = "1";
        # The OpenAI-compatible endpoint on loopback, keyless.
        LOSOS_TAG_URL = cfg.url;
      }
      // lib.optionalAttrs (model != "auto") {
        # The box-wide model an assistant without its own falls back to;
        # on "auto" the box's pick in /run/losos/ai-model.env, which wins.
        LOSOS_TAG_MODEL = model;
      }
      // lib.optionalAttrs (cfg.meshUrl != "") {
        # The network's own endpoint: in a mesh, the llama.cpp head the
        # edge runs for a model group, which is how a small box asks a
        # model no box holds alone.
        LOSOS_TAG_MESH_URL = cfg.meshUrl;
        LOSOS_TAG_MESH_MODEL = if cfg.meshModel != "" then cfg.meshModel else model;
      };
    };

  };
}
