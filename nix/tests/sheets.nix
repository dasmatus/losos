# Not a VM: evaluates the published install configuration and asserts the
# load-bearing pieces of the Sheets integration: the service runs as its own
# user with a hardened unit, the Unix socket is the only listener, and the
# front vhost proxies /sheets/api/ behind the sign-in check.
{
  pkgs,
  lib ? pkgs.lib,
  config,
}:

let
  must = cond: msg: if cond then true else throw "nix/tests/sheets.nix: ${msg}";
  routes = config.services.nginx.virtualHosts."losos-front".locations;
  unit = config.systemd.services.losos-sheets.serviceConfig;
in
assert must config.losos.sheets.enable
  "losos.sheets.enable is off: the app vanished from the appliance";
assert must (lib.elem "/sheets/api/" (
  builtins.attrNames routes
)) "no /sheets/api/ location on the front vhost";
assert must (
  routes."/sheets/api/".proxyPass == "http://unix:/run/losos-sheets/http.sock"
) "the Sheets route no longer goes to the service's Unix socket";
assert must (lib.hasInfix "/bin/losos-sheets" unit.ExecStart)
  "the Sheets service does not run the backend binary";
assert must (
  unit.User == "losos-sheets" && unit.Group == "losos-sheets"
) "the Sheets service must not run as root";
assert must (
  unit.StateDirectoryMode == "0700" && unit.RuntimeDirectoryMode == "0750"
) "the Sheets state or runtime directory became group/world readable";
assert must (
  unit.ProtectSystem == "strict" && unit.NoNewPrivileges && unit.MemoryDenyWriteExecute
) "the Sheets service lost its sandbox";
assert must (lib.elem "losos-sheets" config.users.users.nginx.extraGroups)
  "nginx cannot open the Sheets socket";
assert must (lib.hasInfix "auth_request /internal/losos-sheets-authz"
  routes."/sheets/api/".extraConfig
) "the Sheets API lost its sign-in check";
pkgs.runCommand "losos-sheets-check" { } ''
  echo "sheets module invariants hold" > $out
''
