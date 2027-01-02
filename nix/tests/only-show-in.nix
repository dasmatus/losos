# Eval check of "only show in" (modules/only-show-in.nix) on the published
# `install` configuration: an entry hides its options and keeps its switch
# off until the box's release reaches it, and nix/only-show-in.nix names
# only options that exist.
{ pkgs, install }:

let
  inherit (pkgs) lib;
  listed = lib.attrNames (import ../only-show-in.nix);
  unknown = lib.filter (
    name: !lib.hasAttrByPath (lib.splitString "." name) install.options.losos
  ) listed;

  # Chat as a group, one switch below another group, and an option that is
  # no switch, all for v9.2.0. The owner's file turns both switches on.
  features = {
    "chat" = "v9.2.0";
    "log-not-there" = "v9.2.0";
    "chat.gifs.enable" = "v9.2.0";
    "hostName" = "v9.2.0";
  };
  boxOf =
    release:
    let
      box = install.extendModules {
        modules = [
          {
            losos.chat.enable = true;
            lososInternal.onlyShowIn = { inherit release; features = lib.mkForce features; };
          }
        ];
      };
      document = import ../options-doc.nix { inherit lib; inherit (box) options config; };
      row = name: lib.findFirst (one: one.name == name) (throw "no row for ${name}") document.options;
    in
    {
      on = box.config.losos.chat.enable;
      hidden = map (name: (row name).hidden) [ "chat.enable" "chat.ssoPort" "hostName" "cloud.enable" ];
      name = box.config.losos.hostName;
    };

  waiting = { on = false; hidden = [ true true true false ]; name = install.config.losos.hostName; };
  shown = { on = true; hidden = [ false false false false ]; name = install.config.losos.hostName; };
  expected = {
    "v9.1.9" = waiting;
    "v9.2.0-rc.1" = shown;
    "v9.2.0" = shown;
    "v9.10.0" = shown;
  };
  wrong = lib.filter (release: boxOf release != expected.${release}) (lib.attrNames expected);
  problems =
    lib.optional (unknown != [ ]) "nix/only-show-in.nix names no option: ${toString unknown}"
    ++ map (release: "a box on ${release}: ${builtins.toJSON (boxOf release)}") wrong;
in
if problems == [ ] then
  pkgs.runCommand "losos-only-show-in" { } "echo ${toString (lib.length listed)} waiting > $out"
else
  throw (lib.concatStringsSep "\n" problems)
