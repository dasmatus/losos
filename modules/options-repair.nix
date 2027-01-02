# Repairing broken apps and Store services with OpenCode (modules/repair.nix).
# Imported by modules/options-split.nix.
{ lib, ... }:
{
  options.losos.repair = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Let the box repair an app or a Store service that does not start.
        It first tries the Compose file the project gives out on Docker Hub
        or GitHub, changed to fit the box and checked for anything that gets
        around its protections. If that does not help it uses OpenCode, a
        program that asks a language model. The model runs
        at OpenCode, not on this box: OpenCode gets the service's settings
        and the error lines of its log with every password, name and address
        taken out, and searches the web for how the software is set up. A
        service with an image from a private registry, or from one that is
        not known to be public, is never sent. A change that does not help is
        taken back. Works only while losos.ai.disable is off.
      '';
    };
    automatic = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Start a repair as soon as a service does not work. Off, the box
        repairs only what somebody presses Repair on. The same settings are
        tried once, and each service at most three times a day.
      '';
    };
  };

  options.lososInternal.repair.authority = lib.mkOption {
    type = lib.types.nullOr lib.types.path;
    default = null;
    internal = true;
    description = "The certificate authority of a test's stand-in servers.";
  };
}
