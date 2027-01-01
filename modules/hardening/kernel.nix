# The kernel settings of the baseline that losos-project/common's hardening
# module does not carry (../hardening.nix sets that one).
{ lib, config, ... }:

lib.mkIf config.losos.hardening.enable {
  boot.kernelParams = [
    # /proc/PID/mem writes through page protections by default, so a process
    # can patch its own read-only code. /proc is noexec already (NixOS), but
    # noexec does not stop this.
    "proc_mem.force_override=never"
    # No 32-bit system calls: nothing on the box is a 32-bit program. A
    # container image that is one stops running; a virtual machine does not.
    "ia32_emulation=0"
  ];

  # Newer versions of losos-project/common set these two themselves. As
  # defaults they give way to it, where a plain value would be a clash.
  boot.kernel.sysctl = lib.mapAttrs (_: lib.mkDefault) {
    # The most address randomisation x86-64 has for mmap; the default is 28.
    "vm.mmap_rnd_bits" = 32;
    # Ignore a stray RST for a connection that is closing (RFC 1337).
    "net.ipv4.tcp_rfc1337" = 1;
  };
}
