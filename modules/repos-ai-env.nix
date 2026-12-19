# LosOS Repos's environment for LosOS Reviewer and the issue breakdown
# (backend/src/forge/reviewer/): the box's one model on its Ollama, with the
# one context window every AI feature shares, so Ollama never loads it
# twice. With the AI switched off the reviewer is off and its setting says
# why. Imported by modules/repos.nix.
{ config, lib }:
let
  ai = config.losos.ai;
  on = !ai.disable;
in
lib.optionalAttrs (on && (ai.review.enable || ai.issues.enable)) {
  LOSOS_REVIEWER_URL = "http://127.0.0.1:11434";
  LOSOS_REVIEWER_CONTEXT = toString config.lososInternal.ai.contextTokens;
}
# A named model; on "auto" the box's pick in /run/losos/ai-model.env
# (modules/builder.nix), which wins over this either way.
// lib.optionalAttrs (config.lososInternal.ai.model != "auto") {
  LOSOS_REVIEWER_MODEL = config.lososInternal.ai.model;
}
// {
  LOSOS_AI_DISABLE = if ai.disable then "1" else "0";
  LOSOS_AI_REVIEW = if on && ai.review.enable then "1" else "0";
  LOSOS_AI_ISSUES = if on && ai.issues.enable then "1" else "0";
  LOSOS_AI_THINKING = if ai.thinking then "1" else "0";
}
