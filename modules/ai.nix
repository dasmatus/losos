# AI master switch: what is actually on once `losos.ai.disable` and each
# feature's own toggle are applied, as environment for lososd and a JSON
# document the pages can read.
#
# The options live in modules/options.nix. This module only publishes the
# effective flags. Other modules (`builder.nix`, `tag.nix`, `git.nix`,
# `inference-lend.nix`, `calls.nix`, `cloud.nix`, `skypilot.nix`) start no
# model and pull nothing while the master switch is on, even if a feature's
# own enable is true.
{
  config,
  lib,
  ...
}:

let
  cfg = config.losos.ai;
  on = flag: !cfg.disable && flag;
  flags = {
    disable = cfg.disable;
    office = on cfg.office.enable;
    assistant = on config.losos.assistant.enable;
    builder = on config.losos.builder.enable;
    tag = on config.losos.tag.enable;
    review = on cfg.review.enable;
    issues = on cfg.issues.enable;
    lend = on config.losos.inference.lend.enable;
    skypilot = on config.losos.edge.skypilot.enable;
    callsAgent = on config.losos.calls.agent.enable;
    faces = on config.losos.cloud.photos.faces;
  };
  bit = b: if b then "1" else "0";
in
{
  config = {
    environment.etc."losos/ai.json".text = builtins.toJSON flags;

    # Always set, so a missing variable never means "on" in production.
    systemd.services.lososd.environment = {
      LOSOS_AI_DISABLE = bit flags.disable;
      LOSOS_AI_OFFICE = bit flags.office;
      LOSOS_AI_ASSISTANT = bit flags.assistant;
      LOSOS_AI_BUILDER = bit flags.builder;
      LOSOS_AI_TAG = bit flags.tag;
      LOSOS_AI_REVIEW = bit flags.review;
      LOSOS_AI_ISSUES = bit flags.issues;
      LOSOS_AI_LEND = bit flags.lend;
      LOSOS_AI_SKYPILOT = bit flags.skypilot;
      LOSOS_AI_CALLS_AGENT = bit flags.callsAgent;
      LOSOS_AI_FACES = bit flags.faces;
    };
  };
}
