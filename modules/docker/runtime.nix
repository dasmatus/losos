# An OCI runtime with an AppArmor profile (modules/docker/apparmor.nix): a
# front that writes the profile's name where the runtime reads it and then
# runs the real runtime with the same arguments.
#
#   create, run   the bundle's config.json
#   exec          the process file: runc starts a `docker exec`, health
#                 checks included, with no profile unless that file names
#                 one
#
# A container that was given /dev/kvm runs a machine of its own (QEMU), which
# cannot use KVM inside another. Every call for it goes to `kvmOwner`, if there
# is one. Calls after create name no bundle; containerd makes them from inside
# it.
#
# Docker's own plugins (ports.nix) go to `plugins`: Docker talks to them over a
# socket in their files, which does not reach into a krun machine, and they
# may open what no container may, the engine's socket. containerd keeps them
# in a namespace of their own, so no container can pass for one.
#
# The program that runs a krun machine opens each file the machine looks at on
# the box and keeps it open, so the usual 1024 files are gone once a program
# of some size has started ("No file descriptors available"). `manyFiles`
# lifts the soft limit to the hard one for it. Inside the machine nothing
# changes.
#
# Where the kernel runs no AppArmor (switched off, or on and not rebooted
# yet) the container starts without one. Where it does, any failure here
# stops the container: it never starts unconfined.
{ pkgs }:
{
  name,
  runtime,
  profile,
  plugins,
  kvmOwner ? null,
  manyFiles ? false,
}:
let
  jq = "${pkgs.jq}/bin/jq";
in
pkgs.writeShellScriptBin name ''
  set -eu
  runtime=${runtime}
  profile=${profile}
  bundle=$PWD
  process=
  command=
  enabled=
  previous=
  for word in "$@"; do
    case "$previous" in
      --bundle | -b) bundle=$word ;;
      --process | -p) process=$word ;;
    esac
    case "$word" in
      --bundle=*) bundle=''${word#--bundle=} ;;
      --process=*) process=''${word#--process=} ;;
      create | run | exec) command=''${command:-$word} ;;
    esac
    previous=$word
  done
  read -r enabled 2>/dev/null </sys/module/apparmor/parameters/enabled || true

  # name_profile FILE KEY: sets the profile, in place.
  name_profile() {
    [ "$enabled" = Y ] || return 0
    ${jq} -c --arg profile "$profile" "$2 = \$profile" "$1" >"$1.losos"
    ${pkgs.coreutils}/bin/mv "$1.losos" "$1"
  }

  ${pkgs.lib.optionalString (kvmOwner != null) ''
    if [ -e "$bundle/config.json" ] &&
      ${jq} -e 'any(.mounts[]?; .source == "/dev/kvm")' "$bundle/config.json" >/dev/null; then
      runtime=${kvmOwner.runtime}
      profile=${kvmOwner.profile}
    fi
  ''}
  case "$bundle/" in
    */plugins.moby/*)
      runtime=${plugins.runtime}
      profile=${plugins.profile}
      ;;
  esac
  case "$command" in
    create | run) name_profile "$bundle/config.json" .process.apparmorProfile ;;
    exec) name_profile "$process" .apparmorProfile ;;
  esac
  ${pkgs.lib.optionalString manyFiles ''
    [ "$runtime" != ${runtime} ] || ulimit -Sn "$(ulimit -Hn)"
  ''}
  exec "$runtime" "$@"
''
