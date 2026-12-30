# Eval check: who sets each option of the published `install` configuration
# (nix/options-managed.nix), against its option document. It fails when an
# option a running box can change is neither managed by the gateway nor kept
# on the box with a reason, when an entry of the list names no option, and
# when one that must stay with the box became managed.
{ pkgs, install }:

let
  inherit (pkgs) lib;
  list = import ../options-managed.nix { inherit lib; };
  document = import ../options-doc.nix {
    inherit lib;
    inherit (install) options config;
  };
  inherit (document) options;
  names = map (option: option.name) options;

  entries = lib.concatLists (lib.attrValues list.owner) ++ list.perBox;
  covers = prefix: name: name == prefix || lib.hasPrefix "${prefix}." name;
  unused = lib.filter (entry: !lib.any (covers entry) names) entries;

  managed = map (option: option.name) (lib.filter (option: option.managed or false) options);
  undecided = lib.filter (
    option: (option.managed or false) == (option ? ownerOnly)
  ) options;

  # What a gateway would need to take a box over for good, by name.
  mustStay = [
    "upgradeFlakeUri"
    "cache.substituters"
    "cache.trustedPublicKeys"
    "autoprovision.trustedKeys"
    "access.gpgKeys"
    "admin.enable"
    "identity.enable"
    "edgeGateway.registrarUrl"
    "edgeGateway.tokenFile"
    "edgeGateway.tunnelPinFile"
    "shared.fscrypt.keyFile"
    "kindashared.fscrypt.keyFile"
    "targetDrives"
    "tpm.enable"
  ];
  leaked = lib.filter (name: lib.elem name managed || !lib.elem name names) mustStay;

  # One of each section the gateway has to cover.
  mustReach = [
    "sharingMyStorage"
    "sharingLocally"
    "cluster.enable"
    "ai.disable"
    "ai.model"
    "inference.lend.enable"
    "chat.enable"
    "cloud.trashDays"
    "hardening.usbguard"
    "hostName"
    "store.enable"
    "updates.channel"
  ];
  missing = lib.filter (name: !lib.elem name managed) mustReach;

  say = what: found: lib.optional (found != [ ]) "${what}: ${lib.concatStringsSep ", " found}";
  problems =
    say "neither managed nor kept on the box (nix/options-managed.nix)" (
      map (option: option.name) undecided
    )
    ++ say "listed in nix/options-managed.nix, but no such option" unused
    ++ say "must stay with the box" leaked
    ++ say "must be managed by the gateway" missing;
in
if problems == [ ] then
  pkgs.runCommand "losos-managed-options" { } "echo ${toString (lib.length managed)} managed > $out"
else
  throw (lib.concatStringsSep "\n" problems)
