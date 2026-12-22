# Under TCG udev can take past systemd's 90 seconds for the console the test
# shell needs, and Synapse past five minutes to start (appliance-vm.nix).
# patient-boot.py is the driver's half.
{ lib, ... }:
{
  systemd.settings.Manager = {
    DefaultDeviceTimeoutSec = lib.mkForce 1200;
    DefaultTimeoutStartSec = lib.mkForce 1800;
  };
}
