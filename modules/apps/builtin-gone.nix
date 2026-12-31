# The box's own apps (losos.apps.builtin) that are no longer in the list.
# Docker brings a stack back by itself after every start, so leaving the unit
# out is not enough: what builtin.nix marked and is not listed is taken away.
# Its data stays in the owner's side, as with a removed app.
{
  pkgs,
  lib,
  config,
  ...
}:
let
  common = import ./common.nix { inherit pkgs lib config; };
  kept = lib.optionals common.appsOn common.builtinNames;
in
{
  config = lib.mkIf config.losos.docker.enable {
    systemd.services.losos-builtin-gone = {
      description = "Take away the box's own apps that are no longer listed";
      wantedBy = [ "multi-user.target" ];
      after = [ "losos-docker-notshared.service" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
      };
      script = ''
        for mark in /var/lib/losos-stacks/held/app-*/builtin; do
          [ -e "$mark" ] || continue
          name=$(basename "$(dirname "$mark")")
          case " ${lib.concatMapStringsSep " " (name: "app-${name}") kept} " in
            *" $name "*) ;;
            *) ${lib.getExe common.deploy} down notshared "$name" \
              && ${lib.getExe config.lososInternal.appPool.tool} rest "$name" || true ;;
          esac
        done
      '';
    };
  };
}
