# nixos-test-vms config for LosOS Repos's issues in LosOS Office
# (admin-ui/app/src/repos/tracker/embed/, `<Issue>` and `<Board>`): a box
# with LosOS Cloud, LosOS Repos and LosOS Login behind the real front vhost.
#
# The owner has a project LOS with three issues; Eva has a private project
# SEC the owner may not read. A document names LOS-1, SEC-1 and a board of
# LOS's open issues; a presentation names LOS-1 and every LOS issue.
# Chromium (nix/tests/office-embeds-shots.ts) signs in as the owner and
#
#   * sees LOS-1 with its title and SEC-1 as "Not available", its title
#     nowhere on the page, and the board's columns;
#   * changes LOS-2 in LosOS Repos and sees the board follow;
#   * adds LOS-3 and a board of bugs from the Insert menu's picker;
#   * plays the presentation with both drawn live;
#
# and the box then holds the document with `<Issue id="LOS-3" />` and the
# board the picker wrote. With `beforeUi` given, the box switches to that
# admin UI (specialisation `before`) for the pictures' "before" column.
{
  pkgs,
  beforeUi ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  noLab = import ./admin-ui-without-lab.nix;

  garden = pkgs.writeText "Garden.paper" ''
    # Garden

    Next up is <Issue id="LOS-1" />, and <Issue id="SEC-1" /> is not ours.

    <Board project="LOS" state="open" layout="board" title="Open in the garden" />
  '';

  status = pkgs.writeText "Status.slides" ''
    <Slide layout="content">
    # Garden status

    <Issue id="LOS-1" />

    <Board project="LOS" />
    </Slide>
  '';

  shots = pkgs.writeShellScriptBin "office-embeds-shots" ''
    export PLAYWRIGHT_CORE=${pkgs.playwright-driver}/index.mjs
    export PLAYWRIGHT_BROWSERS_PATH=${
      pkgs.playwright-driver.browsers.override {
        withFirefox = false;
        withWebkit = false;
      }
    }
    export PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true
    exec ${pkgs.bun}/bin/bun ${./office-embeds-shots.ts} "$@"
  '';
in

pkgs.testers.nixosTest {
  name = "losos-office-embeds";

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/mdns.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/cloud.nix
        ../../modules/repos.nix
      ];
      networking.hostName = "mattbox";
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = noLab lososPkgs.losos-admin-ui;
        cloud.enable = true;
        git.enable = true;
        mdns.enable = true;
      };
      specialisation = lib.mkIf (beforeUi != null) {
        before.configuration.losos.admin.ui = lib.mkForce (noLab beforeUi);
      };
      environment.systemPackages = [
        pkgs.jq
        pkgs.curl
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    laptop = _: {
      services.avahi = {
        enable = true;
        nssmdns4 = true;
      };
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
        shots
      ];
      fonts.packages = [ pkgs.dejavu_fonts ];
      virtualisation = {
        memorySize = 3072;
        cores = 2;
        diskSize = 3072;
        vlans = [ 1 ];
      };
    };
  };

  testScript = ''
    import json
    import urllib.parse

    HOST = "mattbox.local"
    BASE = f"https://{HOST}"
    CA = "/etc/losos-box.pem"
    PASSWORD = "Correct-Horse-Battery-9"
    BEFORE = ${if beforeUi == null then "False" else "True"}

    box.start()
    box.wait_for_unit("nginx.service")
    box.wait_for_unit("lososd.service")
    box.wait_for_unit("losos-cloud.service")
    box.wait_for_unit("losos-repos.service")
    box.wait_for_open_port(3000)
    laptop.start()
    laptop.succeed("true")

    cert = box.succeed("cat /var/lib/losos-tls/cert.pem")
    laptop.succeed(f"cat > {CA} <<'EOF'\n{cert}EOF")
    git_admin = box.succeed("cat /var/lib/losos-repos/admin-token").strip()

    def ok(method, path, body=None, token=None):
        args = f"-s -o /tmp/forge -w '%{{http_code}}' -X {method} -H 'Authorization: token {token or git_admin}'"
        if body is not None:
            box.succeed(f"cat > /tmp/forge-body <<'EOF'\n{json.dumps(body)}\nEOF")
            args += " -H 'Content-Type: application/json' --data-binary @/tmp/forge-body"
        code = int(box.succeed(f"curl {args} http://127.0.0.1:3000/api/v1{path}"))
        out = box.succeed("cat /tmp/forge")
        assert code in (200, 201, 204), (method, path, code, out)
        return json.loads(out) if out.strip() else None

    def token_for(login):
        return ok("POST", f"/admin/users/{login}/tokens",
                  {"name": "laptop", "scopes": ["write:issue", "read:user"], "replace": True})["token"]

    def dav(name, upload=None):
        put = f"-T {upload} " if upload else ""
        return laptop.succeed(
            f"curl -sf --cacert {CA} -u 'matus:{PASSWORD}' {put}'{BASE}/remote.php/webdav/{urllib.parse.quote(name)}'"
        )

    with subtest("the owner claims the box"):
        laptop.wait_until_succeeds(f"getent hosts {HOST}", timeout=120)
        laptop.wait_until_succeeds(f"curl -sf --cacert {CA} {BASE}/api/setup/claim | jq -e .ready", timeout=600)
        out = laptop.succeed(
            f"curl -s --cacert {CA} -w '\\n%{{http_code}}' -X POST {BASE}/api/setup/claim"
            " -H 'Content-Type: application/json'"
            f" -d '{json.dumps({"name": "matus", "password": PASSWORD})}'"
        )
        assert out.rsplit("\n", 1)[1] == "200", out
        box.wait_for_unit("authelia-losos.service")
        box.wait_for_open_port(9091)

    with subtest("the owner's project LOS and Eva's private SEC"):
        ok("PUT", "/admin/users/notshared", {"full_name": "Matus", "email": "matus@mattbox.local"})
        ok("PUT", "/admin/users/eva", {"full_name": "Eva", "email": "eva@mattbox.local"})
        owner = token_for("notshared")
        eva = token_for("eva")
        ok("POST", "/tracker/projects", {"name": "Garden", "key": "LOS", "visibility": "private"}, token=owner)
        ok("POST", "/tracker/projects/LOS/labels", {"name": "bug", "color": "#d33a2c"}, token=owner)
        for fields in [
            {"title": "Fix the rain barrel tap", "category": "started", "labels": ["bug"], "assignee": "notshared"},
            {"title": "Plant tomatoes", "category": "unstarted"},
            {"title": "Buy seeds", "category": "done", "labels": ["bug"]},
        ]:
            ok("POST", "/tracker/issues", {"project": "LOS", **fields}, token=owner)
        ok("POST", "/tracker/projects", {"name": "Surprise", "key": "SEC", "visibility": "private"}, token=eva)
        ok("POST", "/tracker/issues", {"project": "SEC", "title": "Surprise party for Matus"}, token=eva)
        # The owner may not read it: the tracker says only that there is none.
        code = box.succeed(
            f"curl -s -o /dev/null -w '%{{http_code}}' -H 'Authorization: token {owner}'"
            " http://127.0.0.1:3000/api/v1/tracker/issues/SEC-1"
        )
        assert code == "404", code

    with subtest("a document and a presentation arrive over WebDAV"):
        laptop.wait_until_succeeds(
            f"curl -sf --cacert {CA} -u 'matus:{PASSWORD}' -X PROPFIND -H 'Depth: 0' {BASE}/remote.php/webdav/ -o /dev/null",
            timeout=120,
        )
        dav("Garden.paper", "${garden}")
        dav("Status.slides", "${status}")

    with subtest("Chromium sees the issues live, picks more, and plays them"):
        try:
            laptop.succeed(f"office-embeds-shots {BASE} matus '{PASSWORD}' /tmp/shots/after >&2")
        finally:
            laptop.copy_from_machine("/tmp/shots/after", "shots")

    with subtest("the box holds what the picker wrote"):
        doc = dav("Garden.paper")
        assert '<Issue id="LOS-3" />' in doc, doc
        assert '<Board project="LOS" label="bug" layout="board" />' in doc, doc
        assert "Surprise" not in doc, doc
        assert dav("Status.slides") == box.succeed("cat ${status}")
        moved = ok("GET", "/tracker/issues/LOS-2", token=owner)
        assert moved["state"]["category"] == "started", moved

    if BEFORE:
        with subtest("the pictures: the same files before"):
            dav("Garden.paper", "${garden}")
            box.succeed("/run/current-system/specialisation/before/bin/switch-to-configuration test")
            laptop.succeed(f"office-embeds-shots {BASE} matus '{PASSWORD}' /tmp/shots/before --before >&2")
            laptop.copy_from_machine("/tmp/shots/before", "shots")
  '';
}
