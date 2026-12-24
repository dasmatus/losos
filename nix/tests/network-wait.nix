# A box with one port online and one that gets no address switches to
# another system without a failed unit (modules/network-wait.nix).
#
# eth0 is QEMU's network, which hands out addresses. eth1 is the test's
# own, where nobody does. NetworkManager asks there for about three minutes
# by default; the test has it ask for ever, so no clock decides the result.
# Two switches:
#   * with the wait already over and eth1 still without an address;
#   * into a system with other NetworkManager settings, which restarts it
#     and makes it try eth1 from the beginning, as an update does.
{ pkgs }:

pkgs.testers.nixosTest {
  name = "losos-network-wait";

  nodes.box =
    { lib, ... }:
    {
      imports = [ ../../modules/network-wait.nix ];
      networking.networkmanager.enable = true;
      networking.networkmanager.connectionConfig."ipv4.dhcp-timeout" = "infinity";
      # NetworkManager runs both ports, not the test's fixed addresses.
      networking.useDHCP = false;
      networking.interfaces = lib.mkForce { };
      specialisation = {
        other.configuration.environment.etc."losos-other".text = "other";
        restarted.configuration.networking.networkmanager.logLevel = "INFO";
      };
    };

  testScript = ''
    def switch(name):
        print(box.succeed(
            f"/run/booted-system/specialisation/{name}/bin/switch-to-configuration test 2>&1"
        ))
        ports = box.succeed("nmcli -t -f DEVICE,STATE device")
        assert "eth0:connected" in ports and "eth1:connecting" in ports, ports
        # One call each: is-active passes when any of several units is active.
        box.succeed("systemctl is-active network-online.target")
        box.succeed("systemctl is-active NetworkManager-wait-online.service")

    box.wait_for_unit("multi-user.target")
    with subtest("a switch while a port still waits for an address"):
        box.succeed("systemctl start network-online.target")
        assert "starting" in box.succeed("nmcli -g STARTUP general"), "NetworkManager has settled"
        switch("other")

    with subtest("a switch that restarts NetworkManager"):
        switch("restarted")
  '';
}
