# A port without an address does not fail an update.
#
# NetworkManager-wait-online.service gives NetworkManager 60 seconds to
# settle every port. One that has a cable but gets no address keeps it
# trying for about three minutes, though the box is online through another
# port. switch-to-configuration starts the unit again whenever it is not
# up, and one failed unit fails the whole rebuild. The units after
# network-online.target start after a failed wait too, so the wait still
# ends after 60 seconds and only its result is dropped.
{ config, ... }:

{
  systemd.services.NetworkManager-wait-online.serviceConfig.ExecStart = [
    "" # drop the packaged one
    "-${config.networking.networkmanager.package}/bin/nm-online -s -q"
  ];
}
