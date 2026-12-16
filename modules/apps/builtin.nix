# The box's own apps (losos.apps.builtin): shaped like an installed one
# at every boot, from the store, then started; a path on the front door
# (nginx) for the ones that ask for it.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  common = import ./common.nix { inherit pkgs lib config; };
  inherit (common)
    builtinPort
    builtinSource
    builtinTaken
    cfg
    owner
    pkg
    podmanOn
    reserved
    reservedArg
    ;
in
{
  config = lib.mkIf (podmanOn && cfg.builtin != { }) {
    # The box's own apps: shaped like an installed one at every boot, from
    # the store, then started.
    systemd.services = lib.mapAttrs' (
      name: b:
      lib.nameValuePair "losos-builtin-${name}" {
        description = "LosOS app ${name}, one of the box's own";
        wantedBy = [ "multi-user.target" ];
        wants = [ "network-online.target" ];
        after = [
          "network-online.target"
          "user@${toString owner.uid}.service"
        ];
        path = [
          pkgs.yq-go
          config.systemd.package
        ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStop = "${config.systemd.package}/bin/systemctl stop losos-podman-app@${name}.service";
        };
        script = ''
          report=$(mktemp)
          ${pkg}/bin/losos-app-shape \
            --release=${name} --run-as=notshared \
            --reserved="${reservedArg}" \
            --taken=${lib.escapeShellArg (lib.concatStringsSep "," builtinTaken)} \
            --report="$report" --source ${builtinSource name b}/files \
            < ${builtinSource name b}/compose.json
          systemctl restart losos-podman-app@${name}.service
        '';
      }
    ) cfg.builtin;

    services.nginx.virtualHosts."losos-front".locations = lib.mapAttrs' (
      _: b:
      lib.nameValuePair b.path {
        proxyPass = "http://127.0.0.1:${toString (builtinPort b)}/";
        proxyWebsockets = true;
        extraConfig = lib.optionalString b.lanOnly (import ../lan-only.nix) + b.locationConfig;
      }
    ) (lib.filterAttrs (_: b: b.path != null) cfg.builtin);

    assertions = lib.flatten (
      lib.mapAttrsToList (name: b: [
        {
          assertion = builtinPort b == null || !(lib.elem (builtinPort b) reserved);
          message = "losos.apps.builtin.${name}: its port is one the box keeps for itself.";
        }
        {
          assertion = b.path == null || builtinPort b != null;
          message = "losos.apps.builtin.${name}: a path needs x-losos.port in the Compose file.";
        }
        {
          assertion = b.path == null || (lib.hasPrefix "/" b.path && lib.hasSuffix "/" b.path);
          message = "losos.apps.builtin.${name}: the path starts and ends with a slash.";
        }
        {
          assertion = builtins.match "[a-z][a-z0-9-]{0,39}" name != null && !(lib.hasSuffix "-" name);
          message = "losos.apps.builtin.${name}: the name is lower-case letters, digits and dashes.";
        }
      ]) cfg.builtin
    );
  };
}
