# System hardening, staged behind losos.hardening.* (declared in options.nix).
#
# The kernel half (command line, sysctls, the module block list, the IOMMU,
# BPF and hardened_malloc) is losos-project/common's hardening module, which
# LosOS Desktop uses too; this file says what the appliance takes from it.
# The appliance's own half stays here: the /tmp and /dev/shm mounts,
# dbus-broker and the unit sandboxes of nginx and lososd, and in
# modules/hardening/ the clock, setuid programs and /var.
#
# There is no upstream profile to import instead: `profiles/hardened.nix` was
# removed in NixOS 26.05 and `linux_hardened` is a `throw`. So the settings
# are split by what they cost:
#
#   * `losos.hardening.enable` (on by default) is the layer that costs nothing
#     this appliance was using. Nothing in it can take the box off the
#     network, stop a service starting, or stop a container starting.
#   * the other three flags are the ones that can, each on its own switch,
#     all opt-in. AppArmor has no switch: it is always on, for the containers
#     above all (modules/docker/apparmor.nix).
#
# ── The constraint that shapes everything below ──────────────────────────────
#
# This box runs rootless Podman and Docker, and Docker Swarm on the
# mesh (modules/cluster.nix), and most published baselines break a container
# runtime. Each such setting is kept out on purpose and asserted absent in
# nix/tests/hardening.nix:
#
#   * `overlay`, `br_netfilter`, `bridge`, `veth`, `vxlan`, the
#     `nf_conntrack` family, `dm_crypt` and the iSCSI modules must load
#     (containerd, Docker Swarm overlay); none is on the common block
#     list.
#   * `net.ipv4.ip_forward` and `net.bridge.bridge-nf-call-iptables` are not
#     declared in either direction: Docker Swarm sets them at start,
#     and systemd-sysctl would fight them. Nor is `send_redirects`: a node
#     with an overlay network forwards.
#   * `rp_filter` is 2 (loose), not 1. Strict drops the multicast replies on a
#     multi-homed machine, and mDNS is the only way to reach an appliance with
#     no SSH and no shell.
#   * user namespaces stay available (`security.allowUserNamespaces`), or
#     neither containerd nor dockerd starts.
#     `security.lockKernelModules` is not set: NetworkManager
#     and Docker Swarm load modules long after boot.
#   * `/tmp` is a tmpfs without noexec: nix builds execute there, and the
#     nightly unattended rebuild is the box's only self-repair path.
#
# Not lockdown and not `module.sig_enforce`: the box boots nixpkgs' kernel
# image, which carries no module certificates. `nosmt` is not in the
# baseline either: it halves the cores of a mini-PC and has its own flag.
#
# Scope: imported by the `install` system only. The ISO must keep squashfs
# loadable, and hardening an installer that is discarded protects nothing.
{
  lib,
  config,
  ...
}:

let
  cfg = config.losos.hardening;

  # Applied to the host services that terminate untrusted input but must keep
  # writing their own state. No ProtectSystem: lososd rewrites /etc/nixos and
  # nginx writes /var/log/nginx. Never applied to Docker, containerd or
  # what they start: those units exist to create namespaces, mount, load
  # modules and write cgroups for arbitrary workloads.
  commonSandbox = {
    NoNewPrivileges = true;
    ProtectClock = true;
    ProtectHostname = true;
    ProtectKernelLogs = true;
    ProtectKernelModules = true;
    ProtectKernelTunables = true;
    RestrictRealtime = true;
    RestrictSUIDSGID = true;
    LockPersonality = true;
    SystemCallArchitectures = "native";
  };
in
{
  imports = [
    ./hardening/setuid.nix
    ./hardening/time.nix
    ./hardening/var.nix
  ];

  config = lib.mkMerge [
    {
      losos.common.hardening = {
        inherit (cfg) enable;
        # The whole KSPP command line, including the parts that cost
        # throughput: init_on_free is here because the alternative is a box
        # that leaks the LUKS and fscrypt keys it just used. debugfs=off too.
        commandLine = {
          memory = true;
          disableDebugfs = true;
          cpuMitigations = true;
          # Nothing on the box is a 32-bit program. A container image that is
          # one stops running; a virtual machine does not.
          protectProcessMemory = true;
          disable32Bit = true;
        };
        # A device in a Thunderbolt or ExpressCard port can read memory before
        # the IOMMU is up unless early PCI DMA is shut down; a live risk for
        # an appliance on a shelf. The block list only stops the drivers.
        iommu = {
          enable = true;
          disableEarlyPciDma = true;
          amdForceIsolation = true;
        };
        # kexec would replace the kernel past Secure Boot, and hibernation
        # would write RAM, with the /persist key and the fscrypt protector in
        # it, to disk.
        kernelImage = {
          protect = true;
          pageTableIsolation = true;
        };
        # containerd loads eBPF as root; this closes bpf() to everyone else
        # and costs the containers nothing.
        bpf = true;
        # kptr_restrict=2 hides pointers even from root, because on this box
        # root is what an attacker is trying to become, not a person. A crash
        # dump of lososd holds the admin token, so cores go nowhere.
        sysctls = true;
        network = {
          enable = true;
          reversePathFilter = 2;
        };
        userNamespaces = true;
        # The common list: rare protocols, untrusted filesystems (ksmbd too;
        # Samba serves SMB here), FireWire and Thunderbolt, each refused for
        # an explicit modprobe as well.
        modules.blockExplicitLoad = true;

        # These apply whether or not the baseline is on.
        apparmor.enable = config.lososInternal.apparmor;
        nosmt.enable = cfg.nosmt;
        usbguard.enable = cfg.usbguard;
        # Through environment.memoryAllocator, so the AppArmor rules follow.
        # dockerd and containerd are static Go binaries and a container has its
        # own rootfs, so this hardens the host's dynamically linked processes
        # and nothing inside a container; the reason it is opt-in.
        malloc = {
          enable = cfg.malloc;
          preloadFrom = "nixos";
        };
      };
    }

    (lib.mkIf cfg.enable {
      # A separate tmpfs for /tmp, which upstream mounts nosuid,nodev and not
      # noexec. Not `fileSystems."/tmp"`: NixOS masks tmp.mount unless this is
      # set, so that declaration silently mounts nothing.
      boot.tmp.useTmpfs = true;

      # Nothing legitimately executes from /dev/shm. The list merges, so this
      # adds noexec to what NixOS already sets.
      boot.specialFileSystems."/dev/shm".options = [ "noexec" ];

      # Per-message policy in far less C, and lososd's whole privileged
      # surface is a system-bus interface (modules/daemon.nix).
      services.dbus.implementation = "broker";

      systemd.services = lib.mkMerge [
        {
          # The front door terminates every request from the LAN; it has no
          # business in either data home. mDNS needs no entry: systemd-resolved
          # answers it with its upstream unit's stricter sandbox.
          nginx.serviceConfig = commonSandbox // {
            ProtectHome = true;
          };
        }

        # Only when there is a daemon to harden; serviceConfig for a unit
        # modules/daemon.nix did not create would synthesise a broken one.
        (lib.mkIf (config.losos.backend.package != null) {
          lososd.serviceConfig = commonSandbox // {
            # On top of modules/daemon.nix's own. No ProtectSystem: lososd
            # rewrites /etc/nixos, and rebuilds run in transient units.
            #
            # No ProcSubset=pid: it hides /proc/devices and /proc/mounts, and
            # lvm2 refuses to run without them (vgs exits 4), so every "Use
            # reserve" failed. ProtectProc=invisible still hides every other
            # process. nix/tests/invariants.nix pins this.
            ProtectProc = "invisible";
            # No MemoryDenyWriteExecute: Wasmtime's Cranelift compiles the
            # plugins at start, writing machine code and then making it
            # executable; under it lososd restarts forever and every /api/
            # path answers 502. nix/tests/invariants.nix pins this.
            RestrictAddressFamilies = [
              "AF_UNIX"
              "AF_INET"
              "AF_INET6"
            ];
            SystemCallFilter = [ "@system-service" ];
          };
        })
      ];
    })
  ];
}
