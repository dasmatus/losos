# nixos-test-vms config for what an app may write into the stack root
# deploys for it (modules/apps/, backend/src/compose/): the app's text must
# stay inside its own values, and the files root reads must be root's own.
# The test checks:
#
#   1. a Compose file whose image, platform or command holds a line of its
#      own, or a flag, is refused before any stack exists, and nothing it
#      asked for ran;
#   2. an app whose words hold quotes, `$`, `%`, a backslash or a line
#      break runs with each of them as it was sent: a script over lines,
#      an environment value over lines, and a label whose quote does not
#      split it into a second one;
#   3. notshared can neither read nor change what root deploys;
#   4. a symlink notshared lays in place of the app's data folder, or of
#      the app's whole folder, is refused at the next install, not followed
#      and handed over, and a removal deletes nothing behind it.
#
# Slow without KVM: a daemon's first start under TCG takes minutes.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  inherit (import ./app-text-apps.nix { inherit pkgs; }) bodies expected;
in

pkgs.testers.nixosTest {
  name = "losos-app-text";

  nodes.box = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/daemon.nix
      ../../modules/apps
    ];
    losos = {
      backend.package = lososPkgs.losos-ctl;
      identity.enable = false;
      git.enable = false;
    };
    users.groups.notshared.gid = 1000;
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
      homeMode = "700";
    };
    systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];
    environment.systemPackages = [ pkgs.jq ];
    virtualisation = {
      memorySize = 3072;
      cores = 2;
      diskSize = 4096;
    };
  };

  testScript = ''
    import json
    import time

    box.wait_for_unit("lososd.service")
    box.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
    box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health", timeout=1500)
    token = box.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
    api = f"curl -sS -H 'Authorization: Bearer {token}' http://127.0.0.1:8082"
    want = json.loads(box.succeed("cat ${expected}"))
    held = "/var/lib/losos-stacks/held"
    docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
    notshared = "runuser -u notshared --"

    def post(body, status="200"):
        out = box.succeed(f"{api}/api/apps/compose -X POST -H 'Content-Type: application/json' --data @${bodies}/{body}.json -w '\\n%{{http_code}}'")
        assert out.endswith(status), out
        return out

    def phase(release, wanted, timeout=1800):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            app = {a["release"]: a for a in json.loads(box.succeed(f"{api}/api/apps"))["apps"]}.get(release)
            if app and app["phase"] in (wanted, "failed"):
                if app["phase"] != wanted:
                    print(box.succeed(f"cat /var/lib/losos/apps/{release}/job.log || true"))
                assert app["phase"] == wanted, app
                return app
            time.sleep(5)
        raise Exception(f"{release} never reached {wanted}")

    with subtest("text that would leave its value is refused before any stack"):
        for name in ["image", "platform", "command"]:
            print(post(f"bad-{name}", status="400"))
            assert f"bad-{name}" not in box.succeed(f"{api}/api/apps")
            box.fail(f"test -e {held}/app-bad-{name}")
        box.fail("test -e /pwned")

    with subtest("quotes, $, %, backslashes and line breaks arrive as sent"):
        post("quoted")
        phase("quoted", "running")
        data = "/home/notshared/data/apps/quoted/data"
        box.wait_until_succeeds(f"test -s {data}/pem", timeout=300)
        for key in ["word", "args", "pem"]:
            got = box.succeed(f"cat {data}/{key}")
            assert got == want[key], (key, got, want[key])
        one = box.succeed(f"{docker} ps --quiet --filter name=app-quoted_web").strip()
        labels = json.loads(box.succeed(f"{docker} inspect --format '{{{{json .Config.Labels}}}}' {one}"))
        assert labels["note"] == want["note"], labels
        assert not any("evil" in k for k in labels), labels

    with subtest("what root deploys is root's alone"):
        box.succeed(f"test \"$(stat -c %U:%a {held})\" = root:700")
        box.succeed(f"test -s {held}/app-quoted/current/stack.json")
        box.fail(f"{notshared} cat {held}/app-quoted/current/stack.json")
        box.fail(f"{notshared} ls /var/lib/losos-stacks")
        box.fail(f"{notshared} touch /var/lib/losos-stacks/notshared/quoted/x")

    apps = "/home/notshared/data/apps"
    with subtest("a symlink in place of the data folder is refused, not followed"):
        before = box.succeed("stat -c %u:%a /etc")
        box.succeed(f"{notshared} sh -c 'cd {apps}/quoted && mv data away && ln -s /etc data'")
        post("quoted")
        print(phase("quoted", "failed")["message"])
        assert box.succeed("stat -c %u:%a /etc") == before

    with subtest("a link in place of the app's folder aims no change and no delete"):
        box.succeed("mkdir -p /var/lib/victim/data && touch /var/lib/victim/data/keep")
        box.succeed(f"{notshared} sh -c 'cd {apps} && mv quoted quoted.away && ln -s /var/lib/victim quoted'")
        post("quoted")
        print(phase("quoted", "failed")["message"])
        box.succeed(f"{api}/api/apps/remove -X POST -H 'Content-Type: application/json' --data '{{\"release\":\"quoted\"}}'")
        box.wait_until_succeeds(f"! {api}/api/apps | grep -q '\"quoted\"'", timeout=600)
        assert box.succeed("stat -c %U /var/lib/victim/data/keep").strip() == "root"
  '';
}
