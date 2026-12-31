# The small program a PC gets over the network before anything else: iPXE with
# the script below inside it. `undionly.kpxe` is for PCs with a BIOS and
# `snponly.efi` for UEFI; both use the network driver of the PC's own firmware.
#
# The script asks the edge what this PC does next (`GET /netboot/boot`,
# edge/registrar/src/server/manage/installs/boot.rs) and runs the answer. The
# answers are in backend/gateway-core/src/installs/script.rs. They set
# `own_disk` when the PC is to start its own disk, and reset `tries` for a PC
# that is worth waiting for. iPXE is not signed, so Secure Boot refuses it.
{
  pkgs,
  # The port the registrar answers on.
  port,
}:

pkgs.ipxe.override {
  enableDefaultPlatformTargets = false;
  additionalTargets = {
    "bin/undionly.kpxe" = null;
    "bin-x86_64-efi/snponly.efi" = null;
  };
  firmwareBinary = "snponly.efi";
  embedScript = pkgs.writeText "losos.ipxe" ''
    #!ipxe
    set tries:int32 0
    :network
    inc tries:int32
    iseq ''${tries:int32} 6 && goto disk ||
    dhcp || goto network
    set tries:int32 0
    # The edge answers beside the network's own DHCP server.
    set edge ''${proxydhcp/dhcp-server}
    isset ''${edge} || set edge ''${next-server}
    :ask
    inc tries:int32
    iseq ''${tries:int32} 12 && goto disk ||
    chain --autofree http://''${edge}:${toString port}/netboot/boot?mac=''${netX/mac}&model=''${product:uristring} || sleep 5
    isset ''${own_disk} || goto ask
    :disk
    echo LosOS: starting from this PC's own disk
    exit 0
  '';
}
