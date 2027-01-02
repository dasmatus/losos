# The edge gateway on a machine with 512 MB (modules/edge-gateway.nix; its
# own, `losos.edgeGateway.appliance.enable`, not an edge on a server, whose
# operator sizes it). nix/tests/edge-memory.nix boots one and loads it.
#
#   zram       The heap a Go program is not using goes, compressed, into
#              memory itself. Nothing is written to the disk, so nothing
#              secret is either.
#   the cache  The gateway does not update itself, so the reader of LosOS's
#              binary cache starts when something asks it.
{ config, lib, ... }:
{
  config = lib.mkIf config.losos.edgeGateway.appliance.enable {
    zramSwap = {
      enable = lib.mkDefault true;
      memoryPercent = lib.mkDefault 100;
    };
    boot.kernel.sysctl = {
      # Compressed memory is quicker to read back than a disk is.
      "vm.swappiness" = lib.mkDefault 150;
      "vm.page-cluster" = lib.mkDefault 0;
    };
    losos.cache.ghcr.socketActivation = lib.mkDefault true;
  };
}
