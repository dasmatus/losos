# Two boxes that drew the same name, `calm-losos`, on one LAN
# (backend/src/host_name/clash.rs).
#
# Each runs lososd and the box's mDNS (modules/mdns.nix), with its settings
# file in /etc/nixos naming it as the installer would. There is no flake in
# /etc/nixos, so a rename's rebuild fails here; what is asserted is the
# rename lososd writes and queues. Asserts:
#   1. systemd-resolved on one box hears the other answer for calm-losos.local
#      and publishes a suffixed name, and that box's lososd draws a new
#      <adjective>-losos; the other keeps calm-losos;
#   2. a name an edge refuses (announce's 409 file) is drawn again too;
#   3. a name an admin sets is kept through a refusal, and after a reboot.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  overrides = pkgs.writeText "overrides-calm.nix" ''
    { ... }:

    {
      losos.sharingMyStorage = false;
      losos.hostName = "calm-losos";
      losos.gpu.enable = false;
    }
  '';
  box =
    { ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/mdns.nix
      ];
      networking.hostName = "calm-losos";
      losos.backend.package = lososPkgs.losos-ctl;
      losos.mdns.enable = true;
      # As the installer leaves it: a file lososd may rewrite, not a store link.
      systemd.tmpfiles.rules = [
        "d /etc/nixos/modules 0755 root root - -"
        "C /etc/nixos/modules/overrides.nix 0644 root root - ${overrides}"
      ];
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1024;
        cores = 2;
        vlans = [ 1 ];
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-host-name";

  nodes = {
    first = box;
    second = box;
  };

  testScript = ''
    import re
    import time

    PICKED = re.compile(r'losos\.hostName = "([a-z]+-losos)";')
    FILE = "/etc/nixos/modules/overrides.nix"

    def name_in(machine):
        text = machine.succeed(f"cat {FILE}")
        found = PICKED.search(text)
        assert found, text
        return found.group(1)

    def token(machine):
        return machine.succeed(
            "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"
        ).strip()

    def settled(machine):
        # No rebuild running: the next rename or apply is not held back.
        machine.wait_until_succeeds(
            f"curl -fsS -H 'Authorization: Bearer {token(machine)}' localhost:8082/api/status"
            " | jq -e '.state != \"building\"'",
            timeout=300,
        )

    def refuse(machine, hostname):
        machine.succeed(f"mkdir -p /run/losos && echo {hostname} > /run/losos/host-name-refused")

    first.start()
    first.wait_for_unit("lososd.service")
    first.wait_until_succeeds("curl -fsS localhost:8082/api/health")
    second.start()
    second.wait_for_unit("lososd.service")
    second.wait_until_succeeds("curl -fsS localhost:8082/api/health")

    with subtest("the box that loses calm-losos.local on the LAN draws a new name"):
        deadline = time.monotonic() + 600
        while True:
            names = {m.name: name_in(m) for m in (first, second)}
            moved = [n for n, h in names.items() if h != "calm-losos"]
            if moved or time.monotonic() > deadline:
                break
            time.sleep(10)
        print("names:", names)
        assert len(moved) == 1, f"one box should give the name up: {names}"
        loser = first if moved[0] == first.name else second
        winner = second if loser is first else first
        assert name_in(winner) == "calm-losos"
        loser.succeed("journalctl -u lososd | grep -q 'another box holds this name'")
        # It stays given up: one rename, not one per scan.
        time.sleep(60)
        assert name_in(loser) == names[loser.name], name_in(loser)

    with subtest("a name the edge refuses is drawn again"):
        refuse(winner, "calm-losos.losos.cfd")
        winner.wait_until_succeeds(f"! grep -q '\"calm-losos\"' {FILE}", timeout=120)
        winner.wait_until_fails("test -e /run/losos/host-name-refused", timeout=60)
        assert name_in(winner) != "calm-losos", name_in(winner)

    with subtest("a box draws again at most once a day"):
        # The loser drew its name minutes ago: a second clash today is held,
        # so nothing on the LAN can keep the box rebuilding.
        settled(loser)
        drawn = name_in(loser)
        refuse(loser, f"{drawn}.losos.cfd")
        time.sleep(60)
        assert name_in(loser) == drawn, name_in(loser)
        loser.succeed("test -e /run/losos/host-name-refused")

    with subtest("a name an admin sets is kept through a refusal and a reboot"):
        settled(winner)
        body = winner.succeed(f"cat {FILE}")
        named = re.sub(r'losos\.hostName = "[^"]*";', 'losos.hostName = "calm-losos";', body)
        winner.succeed(f"cat > /tmp/apply.nix <<'EOF'\n{named}EOF")
        winner.succeed(
            f"curl -fsS -X POST -H 'Authorization: Bearer {token(winner)}' "
            "--data-binary @/tmp/apply.nix localhost:8082/api/apply"
        )
        assert name_in(winner) == "calm-losos"
        settled(winner)
        refuse(winner, "calm-losos.losos.cfd")
        time.sleep(60)
        assert name_in(winner) == "calm-losos", name_in(winner)
        winner.shutdown()
        winner.start()
        winner.wait_until_succeeds("curl -fsS localhost:8082/api/health")
        refuse(winner, "calm-losos.losos.cfd")
        time.sleep(60)
        assert name_in(winner) == "calm-losos", name_in(winner)
  '';
}
