# The start script of a per-account Docker daemon (modules/docker.nix):
# it picks the default runtime, krun where the daemon user can open
# /dev/kvm and losos-runc otherwise, then execs rootlesskit and dockerd.
#
# On a processor with VT-x or AMD-V, udev loads kvm-intel or kvm-amd during
# coldplug, which can be after this unit starts. The unit's device policy
# admits /dev/kvm only if the node existed when the unit started, so a node
# that turns up later makes the script exit for a restart (Restart=always)
# that admits it. udev opens the node to all (0666) a moment after it is
# made, so the script then waits for read and write access too. Inside a
# machine that QEMU emulates (TCG, `systemd-detect-virt` says qemu) the
# emulated VT-x or AMD-V cannot run libkrun's guest (KVM_EXIT_INTERNAL_ERROR),
# so such a box keeps runc.
#
# `before` runs last before the daemon (swarm-unit.nix).
{
  pkgs,
  kvm,
  before,
}:
account: daemon:
pkgs.writeShellScript "losos-docker-${account}" ''
  runtime=losos-runc
  usable() { [ -c /dev/kvm ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; }
  emulated() { [ "$(${pkgs.systemd}/bin/systemd-detect-virt --vm)" = qemu ]; }
  if ${kvm} && ! emulated && ${pkgs.gnugrep}/bin/grep -qwE 'vmx|svm' /proc/cpuinfo; then
    if ! [ -c /dev/kvm ]; then
      for _ in $(${pkgs.coreutils}/bin/seq 30); do
        [ -c /dev/kvm ] && break
        ${pkgs.coreutils}/bin/sleep 1
      done
      if [ -c /dev/kvm ]; then
        echo "/dev/kvm came after this unit started; restarting to admit it" >&2
        exit 75
      fi
    fi
    for _ in $(${pkgs.coreutils}/bin/seq 30); do
      usable && break
      ${pkgs.coreutils}/bin/sleep 1
    done
  fi
  if ${kvm} && ! emulated && usable; then
    runtime=krun
  fi
  bus=/run/user/$(${pkgs.coreutils}/bin/id -u)/bus
  for _ in $(${pkgs.coreutils}/bin/seq 60); do
    [ -S "$bus" ] && break
    ${pkgs.coreutils}/bin/sleep 1
  done
  if ! [ -S "$bus" ]; then
    echo "the user manager's bus $bus is not there yet; trying again" >&2
    exit 75
  fi
  export DBUS_SESSION_BUS_ADDRESS="unix:path=$bus"
  # Docker keeps the runtime a container was made with, and runc, once the
  # default here, is the one without a profile.
  for saved in "$HOME"/data/containers/*/hostconfig.json; do
    [ -e "$saved" ] || continue
    ${pkgs.gnused}/bin/sed -i 's/"Runtime":"runc"/"Runtime":"losos-runc"/' "$saved"
  done
  ${before}
  echo "default runtime: $runtime" >&2
  exec ${daemon} --default-runtime="$runtime"
''
