# Each account's Docker may search that account's home, to reach the data
# folders of its apps. losos-app-shape gives it that when an app is made, but
# NixOS sets a home back to its mode at every boot and every rebuild, and an
# access list says nothing past a mode of 0700. An app would then find no
# files at its next start, until something was installed.
#
# Search alone: what is in the home keeps its own permissions.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  users = config.users.users;
  homes = lib.filter (account: users ? "docker-${account}" && users.${account}.createHome) (
    lib.attrNames users
  );
in
{
  config = lib.mkIf (config.losos.docker.enable && homes != [ ]) {
    system.activationScripts.lososDockerHomes = {
      deps = [ "users" ];
      text = lib.concatMapStrings (account: ''
        ${pkgs.acl}/bin/setfacl -m u:docker-${account}:x ${lib.escapeShellArg users.${account}.home}
      '') homes;
    };
  };
}
