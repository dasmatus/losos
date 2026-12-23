# What a per-account Docker daemon's unit may reach (modules/docker.nix).
#
# The same settings hold for the daemon's unit and for its user manager's
# (user-manager.nix), whose scopes the containers run in. Everything the
# daemon starts lives in the unit's mount namespace: containerd, the
# containers, and under krun each container's
# VMM (libkrun runs inside the container's own process, so it already has
# the container's namespaces, no capabilities, no new privileges and
# Docker's seccomp filter). This closes what is left around all of them:
#
#   devices     only /dev/kvm and pasta's /dev/net/tun, beside the pseudo
#               devices every process gets (null, zero, random, tty, ...)
#   kernel      no module loading, no clock setting, no realtime
#               scheduling, no personality switch, native syscalls only;
#               the kernel log stays shut by the device policy (/dev/kmsg)
#               and the missing CAP_SYSLOG (/proc/kmsg)
#   sockets     unix, IPv4, IPv6 and netlink (pasta and rootlesskit) only
#   files       /usr, /boot and /etc read-only, a private /tmp
#
# NoNewPrivileges stays off: rootlesskit needs the setuid newuidmap and
# newgidmap to map the sub-ids. ProtectKernelLogs and anything else that
# mounts over part of /proc stays off too: a container's runtime mounts a
# fresh proc in its user namespace, and the kernel refuses that while any
# of /proc is covered.
{
  DevicePolicy = "closed";
  DeviceAllow = [
    "/dev/kvm rw"
    "/dev/net/tun rw"
  ];
  ProtectKernelModules = true;
  ProtectClock = true;
  RestrictRealtime = true;
  LockPersonality = true;
  SystemCallArchitectures = "native";
  RestrictAddressFamilies = [
    "AF_UNIX"
    "AF_INET"
    "AF_INET6"
    "AF_NETLINK"
  ];
  ProtectSystem = "full";
  PrivateTmp = true;
}
