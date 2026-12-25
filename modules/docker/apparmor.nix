# AppArmor for the containers of the per-account Dockers (modules/docker.nix).
#
# Rootless dockerd applies no profile: it cannot see securityfs from its own
# namespaces and may not load policy. So the two halves are split. The host
# loads the profiles at boot (apparmor.service, as root), and runtime.nix,
# in front of runc and krun, names the profile in each container's OCI
# config. The runtime enters it as it starts the container: an unconfined
# process may always give up rights, with no privilege and with
# no-new-privileges set.
#
#   losos-container     a container under runc: its own processes
#   losos-container-vm  a container under krun: the machine monitor, which
#                       holds the guest and never has to run a program
#   losos-docker-plugin Docker's own plugin (ports.nix), which reads the
#                       engine's socket and can do little else
#
# The daemon itself has no profile. The kernel refuses to move a confined
# process with no-new-privileges into another profile, so confining dockerd
# would stop every container that sets it, the store's services among them.
#
# Each profile is compiled when the system is built, so a broken one fails
# the build instead of leaving a box whose containers cannot start.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  abi = "${pkgs.apparmor-profiles}/etc/apparmor.d/abi";
  profile = name: files: compiled name ./apparmor/container.profile files;
  compiled =
    name: text: files:
    pkgs.runCommand "${name}.profile" { nativeBuildInputs = [ pkgs.apparmor-parser ]; } ''
      substitute ${text} $out \
        --replace-fail @NAME@ ${name} \
        --replace-quiet @FILES@ ${lib.escapeShellArg files}
      touch parser.conf
      apparmor_parser --config-file parser.conf --skip-kernel-load --skip-cache \
        --kernel-features ${abi}/5.0 --warn=all --Werror \
        --base ${pkgs.apparmor-profiles}/etc/apparmor.d $out
    '';
in
{
  config = lib.mkIf (config.losos.docker.enable && config.lososInternal.apparmor) {
    security.apparmor = {
      # Where the profiles' abi line is found.
      packages = [ pkgs.apparmor-profiles ];
      policies = {
        losos-container.path = profile "losos-container" "  file,";
        losos-container-vm.path = profile "losos-container-vm" "  / r,\n  /** rwlkm,";
        losos-docker-plugin.path = compiled "losos-docker-plugin" ./apparmor/plugin.profile "";
      };
    };
  };
}
