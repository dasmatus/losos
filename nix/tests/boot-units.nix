# Every unit of the installed appliance comes up, and a switch to a changed
# system goes through. A failed unit is a problem report on a real box; a
# failed firewall.service is a box with no firewall at all.
#
# The node is the `install` module list (appliance-vm.nix). The walk:
#   * boot, let the start-up settle, and fail on any unit that failed or
#     that ended its last run badly, naming each with its journal;
#   * firewall.service is active and its rules are loaded;
#   * switch-to-configuration into a system whose firewall differs (the
#     step nixos-rebuild and the nightly upgrade run) exits 0, and back.
{ pkgs, self }:

pkgs.testers.nixosTest {
  name = "losos-boot-units";
  globalTimeout = 2 * 3600;

  nodes.box =
    { lib, ... }:
    {
      imports = [ (import ./appliance-vm.nix { inherit self; } "losos") ];
      # Under TCG this whole system can take udev past the driver's five
      # minutes for the serial port, and the test shell needs that port.
      systemd.settings.Manager.DefaultDeviceTimeoutSec = lib.mkForce 1200;
      # The AI master switch and Build with AI are off by default; with
      # them the box runs Ollama and the model pull too.
      losos.ai.disable = false;
      losos.builder.enable = true;
      # The same box with one more firewall rule: switching to it reloads
      # firewall.service as a rebuild would.
      specialisation.changed.configuration.networking.firewall.allowedTCPPorts = lib.mkAfter [ 9 ];
    };

  testScript = ''
    import time

    def settle(within):
        deadline = time.monotonic() + within
        while time.monotonic() < deadline:
            state = box.execute("systemctl is-system-running")[1].strip()
            jobs = box.succeed("systemctl list-jobs --no-legend | grep -v auto-restart || true").strip()
            if state in ("running", "degraded") or (state == "starting" and not jobs):
                return state
            time.sleep(10)
        raise Exception(f"start-up did not settle within {within} s: {state}\n{jobs}")

    def bad_units():
        out = box.succeed(
            "systemctl show --type=service --all --property=Id,Result,ActiveState '*'"
        )
        bad = []
        for block in out.split("\n\n"):
            fields = dict(line.split("=", 1) for line in block.splitlines() if "=" in line)
            unit = fields.get("Id", "")
            if not unit:
                continue
            if fields.get("ActiveState") == "failed" or fields.get("Result", "success") != "success":
                bad.append(unit)
        return bad

    def check_units(stage):
        # A unit its own Restart= brings back counts as up; under TCG
        # rootless Docker's containerd can miss its first start-up window.
        deadline = time.monotonic() + 1200
        bad = bad_units()
        while bad and time.monotonic() < deadline:
            print(f"{stage}: waiting on {bad}")
            time.sleep(30)
            bad = bad_units()
        for unit in bad:
            print(box.execute(f"systemctl status --no-pager --lines=40 {unit}")[1])
        assert not bad, f"{stage}: units failed: {bad}"
        # The test network has no way out: the model pull must warn and
        # wait for its timer, never crash or fail.
        log = box.succeed("journalctl -b --no-pager -u losos-ai-model-pull.service")
        assert "could not pull" in log, log
        assert "panic" not in log, log

    def check_firewall():
        box.succeed("systemctl is-active firewall.service")
        box.succeed("iptables -w -S nixos-fw >/dev/null")
        box.succeed("ip6tables -w -S nixos-fw >/dev/null")

    # Under TCG the whole appliance can take longer than the driver's one
    # five-minute wait for the test shell; a box that never boots still
    # fails after the last try.
    box.start()
    for attempt in range(8):
        try:
            box.connect()
            break
        except RuntimeError as e:
            print(f"shell not up yet (try {attempt + 1}): {e}")
    box.wait_for_unit("multi-user.target")

    with subtest("every unit came up after boot"):
        print("settled:", settle(1800))
        check_units("boot")

    with subtest("the firewall is up"):
        check_firewall()
        box.fail("iptables -w -S nixos-fw | grep -q 'dport 9 '")

    with subtest("a switch into a changed system succeeds, and back"):
        box.succeed("/run/booted-system/specialisation/changed/bin/switch-to-configuration test >&2")
        check_firewall()
        box.succeed("iptables -w -S nixos-fw | grep -q 'dport 9 '")
        box.succeed("/run/booted-system/bin/switch-to-configuration test >&2")
        check_firewall()
        box.fail("iptables -w -S nixos-fw | grep -q 'dport 9 '")
        check_units("after the switches")
  '';
}
