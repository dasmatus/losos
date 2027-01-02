# The Compose file of a store service, as an administrator opens, changes and
# puts back (modules/store/service-compose.sh), on the sync script the
# appliance runs, with no VM:
#
#   1. every service of the Store's list is written down as a Compose file,
#      and the box's own check takes that file as it is;
#   2. such a file makes the same service the Store's version does;
#   3. a changed one takes its place, with its own port in the route;
#   4. one the box refuses leaves the version before it, and says why;
#   5. without the file the service is the Store's again;
#   6. a start that ends after another version was asked for says nothing
#      about that one (modules/store/deploy-reported.sh).
{
  pkgs,
  lososCtl ? (import ../packages.nix { inherit pkgs; }).losos-ctl,
}:

let
  machine = pkgs.nixos {
    imports = [
      ../../modules/options.nix
      ../../modules/apps
      ../../modules/quadlets.nix
    ];
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
    };
    users.groups.notshared.gid = 1000;
    losos.store.enable = true;
    losos.docker.enable = true;
    losos.backend.package = lososCtl;
  };
in
pkgs.runCommand "losos-store-own-compose-test"
  {
    nativeBuildInputs = [
      machine.config.lososInternal.store.syncScript
      pkgs.jq
      pkgs.yq-go
    ];
  }
  ''
    listed=${../../backend/store-core/data/services.json}
    source ${./store-own-compose/run.sh}
    source ${../../modules/store/deploy-report.sh}
    source ${../../modules/store/deploy-reported.sh}
    source ${./store-own-compose/reported.sh}
    touch "$out"
  ''
