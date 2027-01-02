# The programs nix/tests/hardening/surface.py runs: two on both nodes, and on
# `plain` a setuid one that prints the environment it was handed.
{
  lib,
  config,
  pkgs,
  ...
}:

{
  security.wrappers = lib.mkIf (!config.losos.hardening.enable) {
    show-environment = {
      setuid = true;
      owner = "root";
      group = "root";
      source = "${pkgs.coreutils}/bin/env";
    };
  };

  environment.systemPackages = [
    pkgs.libcap
    (pkgs.writeShellScriptBin "hello-32" "exec ${pkgs.pkgsi686Linux.hello}/bin/hello")
    (pkgs.writers.writePython3Bin "write-read-only" { } ''
      import ctypes
      import mmap

      # Only a private page can be forced: the kernel gives the writer a copy.
      PRIVATE = mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS
      page = mmap.mmap(-1, mmap.PAGESIZE, flags=PRIVATE)
      page[:3] = b"old"
      address = ctypes.addressof(ctypes.c_char.from_buffer(page))
      libc = ctypes.CDLL(None)
      size = ctypes.c_size_t(mmap.PAGESIZE)
      assert libc.mprotect(ctypes.c_void_p(address), size, mmap.PROT_READ) == 0
      with open("/proc/self/mem", "r+b", buffering=0) as memory:
          memory.seek(address)
          try:
              memory.write(b"new")
          except OSError as refusal:
              print("refused:", refusal)
          else:
              assert ctypes.string_at(address, 3) == b"new"
              print("written")
    '')
  ];
}
