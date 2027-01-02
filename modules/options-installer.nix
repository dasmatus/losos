# losos.installer: the choices the installer otherwise makes by itself, fixed
# when a medium is built. A flag on the installer's command line outranks them.
# Imported by options-split.nix; the other installer options are in options.nix.
{ lib, ... }:
{
  options.losos.installer = {
    carriedSystem = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      internal = true;
      description = ''
        Finished systems and disk layouts the medium installs as they are, with
        no clone and no network, in place of a box. Only the edge gateway's
        medium has them (nix/edge-installer/).
      '';
    };

    speedrun = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      internal = true;
      description = ''
        The speedrun that unpacks the repository of a medium whose
        `losos.installer.bundledFlakeUrl` is a `speedrun+file://` bundle
        (nix/offline-flake.nix sets both).
      '';
    };

    firmware = lib.mkOption {
      type = lib.types.enum [
        "auto"
        "bios"
        "uefi"
      ];
      default =
        let
          v = builtins.getEnv "LOSOS_FIRMWARE";
        in
        if v == "" then "auto" else v;
      defaultText = lib.literalExpression ''"auto" (or $LOSOS_FIRMWARE in an impure build)'';
      description = ''
        The firmware the installed box boots with, fixed on this medium as an
        override. `auto` (the published medium) takes the one that started the
        medium. `bios` installs for legacy BIOS (`--bios`), `uefi` for UEFI
        (`--uefi`), which the installer refuses on a medium booted in BIOS
        mode. A flag typed on the installer's command line still outranks it.
        `LOSOS_FIRMWARE` sets it in an impure build.
      '';
    };

    unlock = lib.mkOption {
      type = lib.types.enum [
        "auto"
        "tpm"
        "keyfile"
        "tang"
        "tang-edge"
      ];
      default =
        let
          v = builtins.getEnv "LOSOS_UNLOCK";
        in
        if v == "" then "auto" else v;
      defaultText = lib.literalExpression ''"auto" (or $LOSOS_UNLOCK in an impure build)'';
      description = ''
        How the installed box's disk is unlocked, fixed on this medium as an
        override. `auto` (the published medium) lets the installer decide by
        itself: the edge's Tang key when the medium's edge answers
        `/health`, unless edgeless, otherwise the TPM2, or the keyfile where
        no chip is visible. Any other value fixes it: `tpm` seals the key to
        the TPM2, `keyfile` keeps it on the boot partition (`--no-tpm`), `tang`
        adds the Tang server named by `losos.installer.unlockTang`,
        `tang-edge` adds the medium's edge. A flag typed on the installer's
        command line still outranks it. `LOSOS_UNLOCK` sets it in an impure
        build; the published medium carries no personal value.
      '';
    };

    unlockTang = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default =
        let
          v = builtins.getEnv "LOSOS_UNLOCK_TANG";
        in
        if v == "" then null else v;
      defaultText = lib.literalExpression "null (or $LOSOS_UNLOCK_TANG in an impure build)";
      description = ''
        A Tang server, `URL#THUMBPRINT`, that the installer uses when
        `losos.installer.unlock` is `tang`. `LOSOS_UNLOCK_TANG` sets it in an
        impure build.
      '';
    };
  };
}
