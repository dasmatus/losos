# Eval check of nix/options-needs.nix against the published `install`
# configuration. It fails when an entry names no option, when a pair it
# lists builds after all, and when GIPHY turned on without a key stops the
# box from building or opens the chat page's policy.
{ pkgs, install }:

let
  inherit (pkgs) lib;
  inherit (import ../options-needs.nix) needs requires;
  names = lib.unique (lib.concatMap (all: lib.attrNames all ++ lib.attrValues all) [ needs requires ]);
  path = lib.splitString ".";
  unknown = lib.filter (name: !lib.hasAttrByPath (path name) install.options.losos) names;

  # The box with these options set, past whatever modules/ set them to.
  boxWith =
    values:
    (install.extendModules {
      modules = lib.mapAttrsToList (name: value: {
        losos = lib.setAttrByPath (path name) (lib.mkForce value);
      }) values;
    }).config;
  failing = box: map (a: a.message) (lib.filter (a: !a.assertion) box.assertions);

  broken = {
    "store.enable" = { "docker.enable" = false; };
    "autoprovision.enable" = { "autoprovision.enable" = true; "hivemind.enable" = false; };
    "cache.substituters" = { "cache.trustedPublicKeys" = [ ]; };
  };
  builds = lib.filter (name: failing (boxWith broken.${name}) == [ ]) (lib.attrNames broken);

  noKey = boxWith { "chat.gifs.giphy.enable" = true; };
  say = what: found: lib.optional (found != [ ]) "${what}: ${lib.concatStringsSep ", " found}";
  problems =
    say "named in nix/options-needs.nix, but no such option" unknown
    ++ say "builds without what nix/options-needs.nix says it requires" builds
    ++ say "GIPHY on without a key does not build" (failing noKey)
    ++ say "GIPHY on without a key opens the chat page to" (
      lib.filter (part: part != "") (lib.attrValues noKey.lososInternal.chatGifs)
    );
in
if problems == [ ] then
  pkgs.runCommand "losos-options-needs" { } "echo ${toString (lib.length names)} options > $out"
else
  throw (lib.concatStringsSep "\n" problems)
