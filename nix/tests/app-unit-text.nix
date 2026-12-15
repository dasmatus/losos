# nixos-test-vms config for what an app may write into the units root
# makes of it (modules/apps.nix, backend/src/compose/). With quadlets on,
# root writes one .container file per service of a `notshared` app and
# starts it, so the app's text must stay inside its own values, and the
# files root reads must be root's own. The test checks:
#
#   1. a Compose file whose image, platform or command would start a unit
#      section of its own, or add Podman flags, is refused before any unit
#      exists, and nothing it asked for ran;
#   2. an app whose words hold quotes, `$`, `%`, a backslash or a line
#      break runs with each of them as it was sent: a script over lines,
#      an environment value over lines, and a label whose quote does not
#      split it into a second, Traefik-routing label;
#   3. notshared rewriting its own project's compose.json, or laying a
#      symlink where root marks a loaded image, changes nothing root
#      writes: the units come from root's own copy;
#   4. a symlink notshared lays in the app's data folder is refused at the
#      next install, not followed and handed to notshared;
#   5. a symlink in place of notshared's projects folder makes neither the
#      install nor the removal delete what it points at.
#
# Slow without KVM: rootless Podman under TCG takes a while per container.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  image = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-hello";
    tag = "1";
    contents = [ pkgs.busybox ];
  };

  # The words the app is started with, and what each must read inside.
  word = ''say "hi" \ $HOME %h'';
  pem = "line one\nline two";
  note = ''v" "traefik.http.routers.evil.entrypoints=port-30001'';
  script = ''
    printf '%s' "$WORD" > /data/word
    printf '%s|' "$@" > /data/args
    printf '%s' "$PEM" > /data/pem
    exec httpd -f -p 8098 -h /data
  '';

  app = release: services: {
    inherit release;
    compose = builtins.toJSON {
      "x-losos" = {
        port = 8098;
        images = [ "${image}" ];
      };
      inherit services;
      volumes.data = { };
    };
  };

  quoted = app "quoted" {
    web = {
      image = "localhost/losos-hello:1";
      entrypoint = [
        "sh"
        "-c"
      ];
      command = [
        script
        "x"
        "two words"
        ''a"q\b''
        "100% $HOME"
      ];
      environment = {
        WORD = word;
        PEM = pem;
      };
      labels.note = note;
      ports = [ "8098" ];
      volumes = [ "data:/data" ];
    };
  };

  # Each would have root run `touch /pwned` from the unit it wrote.
  hostile = {
    image = {
      image = "localhost/losos-hello:1\n[Service]\nExecStartPre=+/bin/sh -c 'touch /pwned'";
    };
    platform = {
      image = "localhost/losos-hello:1";
      platform = "linux/amd64 --privileged --volume /:/host";
    };
    command = {
      image = "localhost/losos-hello:1";
      command = "sleep 1\n[Service]\nExecStartPre=+/bin/touch /pwned";
    };
  };

  bodies = pkgs.runCommand "app-unit-text-bodies" { } (
    ''
      mkdir -p $out
      cp ${pkgs.writeText "quoted.json" (builtins.toJSON quoted)} $out/quoted.json
    ''
    + pkgs.lib.concatStrings (
      pkgs.lib.mapAttrsToList (n: svc: ''
        cp ${
          pkgs.writeText "${n}.json" (builtins.toJSON (app "bad-${n}" { web = svc; }))
        } $out/bad-${n}.json
      '') hostile
    )
  );
  # What notshared writes over its own project's compose.json.
  tampered = pkgs.writeText "compose.json" (
    builtins.toJSON {
      services.web.image = "localhost/losos-hello:1\n[Service]\nExecStartPre=+/bin/touch /pwned";
    }
  );
  expected = pkgs.writeText "expected.json" (
    builtins.toJSON {
      inherit word pem note;
      args = "two words|a\"q\\b|100% $HOME|";
    }
  );
in

pkgs.testers.nixosTest {
  name = "losos-app-unit-text";

  nodes.box = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/daemon.nix
      ../../modules/apps.nix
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
    units = "/etc/containers/systemd/losos-apps"
    notshared = "runuser -u notshared --"

    def post(body):
        out = box.succeed(f"{api}/api/apps/compose -X POST -H 'Content-Type: application/json' --data @${bodies}/{body}.json -w '\\n%{{http_code}}'")
        assert out.endswith("200"), out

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

    with subtest("text that would leave its value is refused before any unit"):
        for name in ["image", "platform", "command"]:
            post(f"bad-{name}")
            app = phase(f"bad-{name}", "failed", timeout=600)
            print(app["message"])
            box.fail(f"test -e {units}/bad-{name}")
            box.fail(f"systemctl cat losos-app-bad-{name}-web.service")
        box.fail("test -e /pwned")

    with subtest("quotes, $, %, backslashes and line breaks arrive as sent"):
        post("quoted")
        phase("quoted", "running")
        data = "/home/notshared/data/apps/quoted/data"
        box.wait_until_succeeds(f"test -s {data}/pem", timeout=300)
        for key in ["word", "args", "pem"]:
            got = box.succeed(f"cat {data}/{key}")
            assert got == want[key], (key, got, want[key])
        labels = json.loads(box.succeed(
          f"{notshared} env XDG_RUNTIME_DIR=/run/user/1000 CONTAINERS_STORAGE_CONF=$(systemctl show -p Environment"
          " losos-app-quoted-web.service | grep -o 'CONTAINERS_STORAGE_CONF=[^ ]*' | cut -d= -f2)"
          " podman inspect --format '{{json .Config.Labels}}' losos-app-quoted-web"
        ))
        assert labels["note"] == want["note"], labels
        assert not any("evil" in k for k in labels), labels

    with subtest("the units come from root's copy, not notshared's"):
        box.succeed("test \"$(stat -c %U:%a /var/lib/losos-podman/held)\" = root:700")
        project = "/var/lib/losos-podman/notshared/projects/quoted"
        box.succeed(f"{notshared} cp ${tampered} {project}/compose.json")
        marker = box.succeed("ls /var/lib/losos-podman/notshared/loaded | head -1").strip()
        box.succeed(f"{notshared} sh -c 'cd /var/lib/losos-podman/notshared/loaded && rm {marker} && ln -s /etc/losos-pwned {marker}'")
        box.succeed("systemctl restart losos-podman-app@quoted.service")
        box.succeed(f"grep -q '^Image=localhost/losos-hello:1$' {units}/quoted/losos-app-quoted-web.container")
        box.fail(f"grep -rq ExecStartPre {units}")
        box.fail("test -e /pwned")
        box.fail("test -e /etc/losos-pwned")

    with subtest("a symlink in the app's data folder is refused, not followed"):
        box.succeed(f"{notshared} sh -c 'rm -rf /home/notshared/data/apps/quoted/data && ln -s /etc /home/notshared/data/apps/quoted/data'")
        post("quoted")
        app = phase("quoted", "failed")
        print(app["message"])
        box.succeed("test \"$(stat -c %U /etc)\" = root")

    with subtest("a link in place of the projects folder aims no delete"):
        box.succeed(f"{notshared} rm -rf /home/notshared/data/apps/quoted/data")
        box.succeed("mkdir -p /var/lib/victim/quoted && touch /var/lib/victim/quoted/keep")
        projects = "/var/lib/losos-podman/notshared/projects"
        box.succeed(f"{notshared} sh -c 'mv {projects} {projects}.away && ln -s /var/lib/victim {projects}'")
        post("quoted")
        print(phase("quoted", "failed")["message"])
        box.succeed("test -e /var/lib/victim/quoted/keep")
        box.succeed(f"{api}/api/apps/remove -X POST -H 'Content-Type: application/json' --data '{{\"release\":\"quoted\"}}'")
        box.wait_until_succeeds(f"! {api}/api/apps | grep -q '\"quoted\"'", timeout=600)
        box.succeed("test -e /var/lib/victim/quoted/keep")
  '';
}
