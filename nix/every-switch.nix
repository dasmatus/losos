# The `install` system with every switch of the settings pages turned on.
#
# CI publishes its closure beside the default system's, because a box only
# downloads what CI published and compiles the rest. Most programs are in the
# default system. The ones behind a switch are not: losos-hivemind and
# losos-volumes come in with the mesh, pm with sharing.
#
# The switches are read from the option document (nix/options-doc.nix), so a
# new one is on here without being listed. Two that cannot be on together are
# split: `apart` names the second, and it gets a system of its own. `off` names
# the ones that only hold others back.
#
# Evaluating it (the flake check) fails when a switch stops the system from
# building. Building it builds all of these systems, so only CI's cache job
# does. `onBox` is the same settings on a box with a name of its own, which no
# cache has, so Nix has to look at every part of it (nix/check-cached.ts).
{ pkgs, install }:

let
  inherit (pkgs) lib;
  document = import ./options-doc.nix {
    inherit lib;
    inherit (install) options config;
  };
  switches = map (option: option.name) (
    lib.filter (option: option.editor.kind == "bool" && !option.readOnly) document.options
  );

  # Each with the reason it is not on beside the others.
  apart = {
    "edgeless" = "keeps every switch that needs an edge gateway off";
  };

  # Each switch that holds others back while it is on, so it is off beside them.
  # The default system has it on.
  off = {
    "ai.disable" = "keeps every AI feature off";
  };

  set = value: name: { losos = lib.setAttrByPath (lib.splitString "." name) (lib.mkForce value); };
  turnOn = set true;

  # What the switches ask for besides themselves. A feature that waits for a
  # later release is held off until then, so this box is from after it.
  rest = {
    losos.hostName = lib.mkForce "every-switch";
    losos.cluster.nodeName = lib.mkForce "every-switch";
    lososInternal.onlyShowIn.release = lib.mkForce "v999.0.0";
  };

  settings = {
    default = [ ];
    together = [
      rest
    ]
    ++ map turnOn (lib.subtractLists (lib.attrNames (apart // off)) switches)
    ++ map (set false) (lib.attrNames off);
  }
  // lib.mapAttrs' (name: _: lib.nameValuePair "apart-${lib.replaceStrings [ "." ] [ "-" ] name}" [
    rest
    (turnOn name)
  ]) apart;

  build = modules: (install.extendModules { inherit modules; }).config.system.build.toplevel;
  named.losos.hostName = lib.mkOverride 40 "a-box";
  unknown = lib.subtractLists switches (lib.attrNames (apart // off));
  systems = lib.mapAttrsToList (name: modules: {
    inherit name;
    path = build modules;
  }) settings;
in
if unknown != [ ] then
  throw "nix/every-switch.nix: no switch is called ${toString unknown}"
else
  pkgs.linkFarm "losos-every-switch" systems
  // {
    onBox = lib.mapAttrs (_: modules: build (modules ++ [ named ])) settings;
  }
