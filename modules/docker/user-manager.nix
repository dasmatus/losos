# The user manager behind each per-account daemon (modules/docker.nix).
#
# Docker hands a container's CPU, memory and process limits to systemd, and
# rootless Docker to its own user's manager, which makes a scope with those
# limits for each container. The scopes are under user@<uid>.service, not
# in the daemon's unit, so that unit gets the daemon's sandbox too: a
# process that reaches the manager can start nothing outside of it.
#
# NixOS picks the uid on each box, so a generator looks it up at boot and on
# every reload. KVM is named by number (10:232) because the manager can
# start before the node exists, and a path that is missing is left out.
{ pkgs, lib }:
let
  sandbox = import ./sandbox.nix;
  line = name: value: "${name}=${if lib.isBool value then lib.boolToString value else toString value}";
  settings = sandbox // {
    DeviceAllow = sandbox.DeviceAllow ++ [ "/dev/char/10:232 rw" ];
  };
  dropIn = pkgs.writeText "losos-docker-user-manager.conf" ''
    [Service]
    ${lib.concatStringsSep "\n" (
      lib.concatLists (lib.mapAttrsToList (name: value: map (line name) (lib.toList value)) settings)
    )}
  '';
in
{
  generator =
    users:
    pkgs.writeShellScript "losos-docker-generator" ''
      while IFS=: read -r name _ uid _; do
        case " ${lib.concatStringsSep " " users} " in
          *" $name "*)
            ${pkgs.coreutils}/bin/mkdir -p "$1/user@$uid.service.d"
            ${pkgs.coreutils}/bin/ln -sf ${dropIn} "$1/user@$uid.service.d/losos-docker.conf"
            ;;
        esac
      done < /etc/passwd
    '';

  # Ends the containers a killed daemon left in its user's scopes.
  clear = pkgs.writeShellScript "losos-docker-clear" ''
    uid=$(${pkgs.coreutils}/bin/id -u)
    kill=/sys/fs/cgroup/user.slice/user-$uid.slice/user@$uid.service/user.slice/cgroup.kill
    if [ -e "$kill" ]; then echo 1 > "$kill"; fi
  '';
}
