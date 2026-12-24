# A rebuild that fails, and where the owner reads why.
#
# lososd starts `nixos-rebuild` as a transient unit. The box here has no
# flake in /etc/nixos, as the demo disk image has none, so an Apply fails at
# once. The reason must be on the page (/api/status), in the journal under
# the unit's name, which Settings › Logs reads, and in the problem report.
# Then the box gets a flake, and rebuild-output/damage.py takes its power
# away, damages its Git repository and fills its disk, and
# rebuild-output/slow-push.py applies while a slow push is running.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in
pkgs.testers.nixosTest {
  name = "losos-rebuild-output";

  nodes.box = {
    imports = [
      ../../modules/options.nix
      ../../modules/daemon.nix
      ../../modules/config-repo.nix
      ../../modules/logs.nix
      ../../modules/problems.nix
    ];
    losos.backend.package = lososPkgs.losos-ctl;
    losos.backend.plugins = lososPkgs.losos-plugins;
    nix.settings.experimental-features = [
      "nix-command"
      "flakes"
    ];
    environment.systemPackages = [ pkgs.gitMinimal ];
    # In memory, as on the box: a power cut damages Nix's cache there too.
    virtualisation.fileSystems."/root/.cache".fsType = "tmpfs";
    virtualisation.fileSystems."/root/.cache".device = "tmpfs";
    virtualisation.memorySize = 1536;
    virtualisation.cores = 2;
  };

  testScript = ''
    import json
    import time

    REASON = "is not part of a flake"

    box.start()
    box.wait_for_unit("lososd.service")
    # lososd loads its plugins before it listens; under TCG that is minutes.
    box.wait_for_open_port(8082, timeout=1200)
    token = box.succeed(
        "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"
    ).strip()
    auth = f"-H 'Authorization: Bearer {token}'"

    def get(path):
        return json.loads(box.succeed(f"curl -fsS {auth} localhost:8082{path}"))

    with subtest("an Apply fails and the page says why"):
        settings = "_:\n{\n  losos.hostName = \"brisk-losos\";\n}\n"
        box.succeed(f"cat > /tmp/overrides.nix <<'EOF'\n{settings}EOF")
        job = json.loads(box.succeed(
            f"curl -fsS {auth} -H 'Content-Type: text/plain' "
            "--data-binary @/tmp/overrides.nix localhost:8082/api/apply"
        ))["job"]
        retry(lambda _: get("/api/status")["state"] == "failed", timeout_seconds=300)
        status = get("/api/status")
        print(status)
        assert status["message"].startswith("rebuild failed (exit 1): error: "), status
        assert REASON in status["message"], status

    unit = f"losos-rebuild-{job}.service"
    print(box.succeed(f"systemctl show -p MemoryPeak,Result {unit}"))

    with subtest("the journal holds the output under the unit's name"):
        box.succeed(f"journalctl -o cat _SYSTEMD_UNIT={unit} | grep -F '{REASON}'")
        box.fail("test -e /var/lib/losos/rebuild.log")

    with subtest("and the problem report carries it"):
        def problem(_):
            return next((p for p in get("/api/problems")["problems"] if p["unit"] == unit), None)

        # The scan runs once a minute.
        retry(lambda last: problem(last) is not None, timeout_seconds=300)
        body = get(f"/api/problems/{problem(True)['id']}")["body"]
        print(body)
        assert REASON in body, body

    with subtest("the log file an older build wrote is removed"):
        box.succeed("touch /var/lib/losos/rebuild.log")
        box.succeed("systemd-tmpfiles --create --remove --boot")
        box.fail("test -e /var/lib/losos/rebuild.log")

    ${builtins.readFile ./rebuild-output/damage.py}
    ${builtins.readFile ./rebuild-output/slow-push.py}
  '';
}
