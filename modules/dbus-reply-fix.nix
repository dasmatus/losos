# libdbus 1.16.6 for the two programs of the box that call other services
# over the system bus through it: switch-to-configuration, which runs as root
# on every rebuild, and wpa_supplicant. Before 1.16.6 libdbus takes any
# signal that carries the right serial for the reply to a call
# (CVE-2026-143951), so a local process could answer in systemd's place.
#
# Only these two are built again. Replacing dbus itself would build most of
# the system from source; what else links it never calls out on the system bus
# here, and the box's own services use zbus, sd-bus or GDBus, which are not
# affected.
#
# Does nothing once nixpkgs ships 1.16.6, and can be deleted then.
{ lib, ... }:
{
  nixpkgs.overlays = [
    (
      _: prev:
      let
        dbus = prev.dbus.overrideAttrs (_: rec {
          version = "1.16.6";
          src = prev.fetchurl {
            url = "https://dbus.freedesktop.org/releases/dbus/dbus-${version}.tar.xz";
            hash = "sha256-siiGVI7CGiqDR7R/MvC5fskRxMrIbEIdwemsUu1NNUo=";
          };
        });
        fixed =
          package:
          if lib.versionOlder prev.dbus.version dbus.version then
            package.override { inherit dbus; }
          else
            package;
      in
      {
        switch-to-configuration-ng = fixed prev.switch-to-configuration-ng;
        wpa_supplicant = fixed prev.wpa_supplicant;
      }
    )
  ];
}
