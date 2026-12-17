# lososInternal.ai: the one model and context window every AI feature
# reads, resolved from losos.ai.* and the older per-feature names.
# Imported by modules/options-split.nix, beside the options it reads.
{
  config,
  options,
  lib,
  ...
}:
{
  # The box's one model and window, as the modules use them: `ai.model`,
  # or, while that is at its default, the first older per-feature name an
  # overrides.nix still sets, so a box that named a model keeps it.
  options.lososInternal.ai = {
    model = lib.mkOption {
      type = lib.types.str;
      internal = true;
      readOnly = true;
      default =
        let
          older = lib.filter (m: m != null) [
            config.losos.builder.model
            config.losos.tag.model
            config.losos.assistant.model
          ];
        in
        if config.losos.ai.model != options.losos.ai.model.default || older == [ ] then
          config.losos.ai.model
        else
          lib.head older;
      description = "The model every AI feature asks (ai.model, or an older per-feature name).";
    };
    contextTokens = lib.mkOption {
      type = lib.types.int;
      internal = true;
      readOnly = true;
      default =
        let
          older = lib.filter (n: n != null) [
            config.losos.builder.contextTokens
            config.losos.assistant.contextTokens
          ];
        in
        if config.losos.ai.contextTokens != options.losos.ai.contextTokens.default || older == [ ] then
          config.losos.ai.contextTokens
        else
          lib.foldl' lib.max 0 older;
      description = "The one context window (ai.contextTokens, or the largest older per-feature one).";
    };
  };
}
