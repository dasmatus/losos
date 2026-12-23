# nixos-test-vms config for the Podman quadlets (modules/quadlets.nix).
#
# The admin web UI runs as a container systemd starts through quadlet, a
# unit of its own: the point of the conversion is that a boot times each
# service apart, so this test reads the timing off the unit as well as
# proving the container works:
#
#   1. the .container file sits in /etc/containers/systemd,
#   2. the image loaded into the account's own Podman store,
#   3. the container serves the SPA on its loopback port, deep links
#      included (the SPA fallback),
#   4. `podman ps` sees it by name,
#   5. and the timing: the microseconds from InactiveExitTimestampMonotonic
#      to ActiveEnterTimestampMonotonic, plus `systemd-analyze
#      critical-chain`, printed for every run and asserted under a
#      generous cap (the container has to come up, not win a race).
#
# Minimal on purpose: no nginx, no lososd, no sign-in. The quadlet
# machinery and the container are what is under test.
{ pkgs }:

let
  # The test's one statement of its numbers and paths: the node's options
  # take them, and the script reads the same.
  uiPort = 8291;
  uiPortStr = toString uiPort;
in

pkgs.testers.nixosTest {
  name = "losos-quadlets";

  nodes.machine =
    { pkgs, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/quadlets.nix
      ];

      # The account the containers run as (the appliance declares it in
      # modules/configuration.nix with its own static uid; the test does
      # the same, uid and all, and the conversion reads it from there).
      users.users.notshared = {
        uid = 1000;
        isNormalUser = true;
        group = "notshared";
      };
      users.groups.notshared = {
        gid = 1000;
      };

      lososInternal.quadlets = {
        enable = true;
        inherit uiPort;
      };

      # A stand-in for the built SPA (nix/packages.nix's losos-admin-ui):
      # the quadlet only has to serve a document root.
      losos.admin = {
        enable = true;
        ui = pkgs.writeTextDir "index.html" "<html><body>quadlet webui</body></html>";
      };

      virtualisation = {
        memorySize = 2048;
        cores = 4;
      };
    };

  testScript = ''
      import json

      machine.start()

      # Podman rootless, as the account the quadlets run under: its store
      # is the one the units get (CONTAINERS_STORAGE_CONF off the unit's
      # own environment).
      conf = machine.succeed(
        "systemctl cat losos-webui.service | grep -o 'CONTAINERS_STORAGE_CONF=[^\"]*'"
      ).strip().split("=", 1)[1]
      podman = f"runuser -u notshared -- env XDG_RUNTIME_DIR=/run/user/1000 CONTAINERS_STORAGE_CONF={conf} podman"

      # 1. The .container file is where the generator reads it.
      machine.succeed("test -e /etc/containers/systemd/losos-webui.container")

      # 2. The prepare unit ran, and the account's store has the image.
      machine.wait_for_unit("losos-quadlet-prepare.service")
      machine.wait_until_succeeds(f"{podman} image exists localhost/losos-webui:local")

      # 3. The web UI container: serving the SPA, fallback included.
      machine.wait_for_unit("losos-webui.service")
      machine.wait_until_succeeds("curl -fsS http://127.0.0.1:${uiPortStr}/ | grep -q 'quadlet webui'")
      # A deep link, which only the SPA fallback can answer:
      machine.succeed("curl -fsS http://127.0.0.1:${uiPortStr}/settings/network | grep -q 'quadlet webui'")

      # 4. Podman runs it, under the name the quadlet sets, in the
      #    account's own store.
      names = machine.succeed(f"{podman} ps --format '{{{{.Names}}}}'")
      assert "losos-webui" in names, f"webui container missing: {names!r}"

      # 5. The timing, the thing the conversion is for: the unit's start
      #    read from its own timestamps.
      def startup_ms(unit):
          out = machine.succeed(
            f"systemctl show {unit} -p InactiveExitTimestampMonotonic --value -p ActiveEnterTimestampMonotonic --value"
          )
          t = [int(x) for x in out.split()]
          return (t[1] - t[0]) / 1000.0

      timings = {"losos-webui.service": startup_ms("losos-webui.service")}
      print(f"STARTUP losos-webui.service: {timings['losos-webui.service']:.0f} ms")
      machine.log(machine.succeed("systemd-analyze critical-chain losos-webui.service"))

      # A generous cap: the container has to come up, not win a race.
      assert timings["losos-webui.service"] < 60_000, timings

      # A restart is a start of its own, timed apart again.
      machine.succeed("systemctl restart losos-webui.service")
      machine.wait_for_unit("losos-webui.service")
      machine.wait_until_succeeds("curl -fsS http://127.0.0.1:${uiPortStr}/ | grep -q 'quadlet webui'")
      again = startup_ms("losos-webui.service")
      print(f"STARTUP losos-webui.service (restart): {again:.0f} ms")

      json.dump(timings, open("quadlet-startup-ms.json", "w"), indent=2)
    '';
}
