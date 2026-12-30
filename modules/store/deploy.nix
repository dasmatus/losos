{
  config,
  lib,
  options,
  pkgs,
  ...
}:

let
  inherit (config.losos.store) enable stateDir;
in
{
  config = lib.mkIf (enable && (options.lososInternal.apps.traefikDir.isDefined or false)) {
    systemd.tmpfiles.rules = [ "d ${stateDir}/deploys 0755 root root -" ];

    # The deploy of one store service (losos-stack). Swarm runs it from
    # then on, so there is nothing left of the unit but how it went. An
    # image that could not be fetched is tried again; a service that does
    # not work (3) is not. The file under `deploys` is what the Store's page
    # shows of it (backend/plugins/services).
    systemd.services."losos-store-stack@" = {
      description = "Deploy the store service %i";
      wants = [ "network-online.target" ];
      after = [
        "network-online.target"
        "losos-stacks-tidy.service"
      ];
      serviceConfig = {
        Type = "oneshot";
        Restart = "on-failure";
        RestartSec = 60;
        RestartPreventExitStatus = 3;
        TimeoutStartSec = "infinity";
      };
      path = [ pkgs.jq ];
      scriptArgs = "%i";
      script = ''
        id=$1
        account=$(< "/var/lib/losos-stacks/held/store-$id/account")
        ${builtins.readFile ./deploy-report.sh}
        ${builtins.readFile ./deploy-reported.sh}
        report="${stateDir}/deploys/$id.json"
        deploy() { ${lib.getExe config.lososInternal.stacks.deploy} up "$account" "store-$id"; }
        RETRIES=$(systemctl show --property NRestarts --value "losos-store-stack@$id.service")
        run_reported "$report" deploy
      '';
    };
  };
}
