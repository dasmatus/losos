# Keeps a feature off and out of the settings pages until the release that
# nix/only-show-in.nix names for it. Imported by modules/options-split.nix.
{
  lib,
  config,
  options,
  ...
}:

let
  cfg = config.lososInternal.onlyShowIn;

  # A release candidate counts as its release: it is where a feature meant
  # for that release is tried.
  number =
    tag:
    let
      parts = builtins.match "v([0-9]+\\.[0-9]+\\.[0-9]+)(-.+)?" tag;
    in
    if parts == null then
      throw "only show in: ${tag} is not a release, such as v1.2.0"
    else
      builtins.head parts;

  waiting = lib.attrNames (
    lib.filterAttrs (_: tag: lib.versionOlder (number cfg.release) (number tag)) cfg.features
  );

  # The switch of an entry: the option itself, or `enable` in its group.
  switchOf =
    name:
    let
      path = lib.splitString "." name;
      found = lib.attrByPath path { } options.losos;
    in
    if lib.isOption found then
      lib.optional (found.type.name == "bool") path
    else
      lib.optional (found ? enable) (path ++ [ "enable" ]);
in
{
  options.lososInternal.onlyShowIn = {
    release = lib.mkOption {
      type = lib.types.str;
      internal = true;
      default = import ../nix/version.nix;
      description = "The release this box counts as. Only a test of a feature that is not shown yet sets it.";
    };
    features = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      internal = true;
      default = import ../nix/only-show-in.nix;
      description = "The first release that shows an option or a group of options.";
    };
    hides = lib.mkOption {
      type = lib.types.functionTo lib.types.bool;
      internal = true;
      readOnly = true;
      default = name: lib.any (entry: name == entry || lib.hasPrefix "${entry}." name) waiting;
      description = "Whether the option of this name waits for a later release. Read by nix/options-doc.nix.";
    };
  };

  config.losos = lib.mkMerge (
    map (path: lib.setAttrByPath path (lib.mkForce false)) (lib.concatMap switchOf waiting)
  );
}
