# nixos-test-vms config for a box that stands still (backend/plugins/problems/
# src/stall.rs, handbook/docs/troubleshooting/stood-still.md).
#
# The test stops the box's own QEMU for longer than systemd's three-minute
# watchdog limit, as a sleeping or overloaded host does, and lets it run
# again. systemd then ends services that were healthy. The test asserts that
#
#   * the Problems list has one entry for the pause, which links its handbook
#     page, and none for a service the pause ended;
#   * a service that hung while the box was running is still listed by name,
#     as hung and not as a crash, and can be reported.
#
# The laptop's pictures are in the derivation's output (screens/).
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  # Reports that it is ready, then does `loop`.
  notifier = limit: loop: {
    serviceConfig = {
      Type = "notify";
      NotifyAccess = "all";
      WatchdogSec = limit;
    };
    script = "${pkgs.systemd}/bin/systemd-notify --ready; ${loop}";
  };
in

pkgs.testers.nixosTest {
  name = "losos-problems-stall";

  nodes = {
    box = {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/problems.nix
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = lososPkgs.losos-admin-ui;
        git.enable = false;
        report.clientId = "Iv23test";
      };
      # A clock that runs on while QEMU is stopped, as a KVM guest's does.
      # The one an emulated CPU gets by default loses the time unnoticed.
      boot.kernelParams = [
        "clocksource=tsc"
        "tsc=reliable"
      ];
      systemd.services = {
        # Never reports in: hung on a box that runs.
        hung = notifier 20 "sleep infinity";
        # Healthy, and always too late to report after a pause.
        steady = notifier 180 ''
          while sleep 60; do
            sleep 2
            ${pkgs.systemd}/bin/systemd-notify WATCHDOG=1
          done
        '';
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
        vlans = [ 1 ];
      };
    };

    laptop = {
      imports = [ screens.browser ];
      environment.systemPackages = [ pkgs.curl ];
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = ''
    import json
    import os
    import signal
    import time

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"

    start_all()
    box.wait_for_unit("lososd.service")
    # lososd loads its plugins before it listens; under TCG that is minutes.
    box.wait_for_open_port(8082, timeout=1200)
    box.wait_for_open_port(443)
    laptop.wait_for_unit("multi-user.target")

    def claim(_):
        claimed = laptop.succeed(
            f"curl -sk -X POST https://{BOX}/api/setup/claim -H 'Host: {BOX}' "
            "-H 'Content-Type: application/json' "
            f"-d '{json.dumps({'name': 'matus', 'password': PASSWORD})}'"
        )
        token.append(json.loads(claimed)["token"])
        return True

    token: list[str] = []
    retry(claim, timeout_seconds=300)
    box.wait_for_unit("losos-login.service")
    box.wait_for_open_port(9091)

    def problems():
        body = box.succeed(
            f"curl -fs -H 'Authorization: Bearer {token[0]}' http://127.0.0.1:8082/api/problems"
        )
        return json.loads(body)["problems"]

    def named(unit):
        return [p for p in problems() if p["unit"] == unit]

    def watchdogs():
        return box.succeed(
            "journalctl -o cat MESSAGE_ID=d9b373ed55a64feb8242e02dbe79a49c | grep \"'watchdog'\" || true"
        )

    with subtest("a service that hangs on a running box is listed as hung"):
        box.systemctl("start hung.service")
        retry(lambda _: named("hung.service") != [], timeout_seconds=300)

    with subtest("frozen for longer than the watchdog's limit, a healthy service is ended"):
        box.succeed("systemctl start steady.service")
        assert box.process is not None
        os.kill(box.process.pid, signal.SIGSTOP)
        time.sleep(200)
        os.kill(box.process.pid, signal.SIGCONT)
        box.wait_until_succeeds("systemctl is-failed steady.service", timeout=120)
        # Two more scans.
        time.sleep(130)
        print(watchdogs())
        assert "steady.service" in watchdogs()

    with subtest("in a browser"):
        plan = {
            "width": 1280,
            "height": 860,
            "shots": [
                {
                    "name": "problems",
                    "path": "/settings/problems",
                    "waitFor": {"selector": "[data-testid=problem]"},
                }
            ],
        }
        laptop.succeed("cat > /tmp/plan.json <<'EOF'\n" + json.dumps(plan) + "\nEOF")
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /tmp/plan.json "
            f"--out /tmp/screens --user matus --password '{PASSWORD}'",
            timeout=1800,
        )
        laptop.copy_from_machine("/tmp/screens", "")

    with subtest("the pause is one entry with a page, and the hung service its own"):
        found = problems()
        print(json.dumps(found, indent=2))
        still = [p for p in found if p["kind"] == "stood-still"]
        assert len(still) == 1 and still[0]["count"] == 1, still
        assert still[0]["documented"]["page"] == "troubleshooting/stood-still", still
        rest = [p for p in found if p["kind"] != "stood-still"]
        assert [p["unit"] for p in rest if p["result"] == "watchdog"] == ["hung.service"], rest
        assert [p for p in rest if p["signal"] == "ABRT"] == [], rest
        assert named("hung.service")[0]["documented"] is None
  '';
}
