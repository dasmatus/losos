# How the gateway's disks differ from a box's (modules/disko.nix): the
# encrypted volume is the root itself. A box starts from an empty root at
# every boot and keeps a list of folders; a gateway keeps all it writes.
{ lib, ... }:

{
  losos.targetDrives = lib.mkDefault [ "/dev/losos-install/drive0" ];
  losos.common.disko = {
    tmpfsRoot.enable = lib.mkForce false;
    persist.mountpoint = lib.mkForce "/";
    persist.mountOptions = lib.mkForce [ "noatime" ];
  };
}
