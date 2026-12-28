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

  nodes = import ./office-embeds-nodes.nix {
    inherit
      pkgs
      lososPkgs
      noLab
      beforeUi
      shots
      ;
  };

  testScript = import ./repos/graph.nix + ''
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

    def ok(field, given=None, token=None):
        return repos_ok(box, field, given, token=token or git_admin)

    def token_for(login):
        return ok("adminTokenCreate",
                  {"login": login, "input": {"name": "laptop", "scopes": ["write:issue", "read:user"], "replace": True}})["token"]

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
        box.wait_for_unit("losos-login.service")
        box.wait_for_open_port(9091)

    with subtest("the owner's project LOS and Eva's private SEC"):
        ok("adminAccountEnsure", {"login": "notshared", "input": {"full_name": "Matus", "email": "matus@mattbox.local"}})
        ok("adminAccountEnsure", {"login": "eva", "input": {"full_name": "Eva", "email": "eva@mattbox.local"}})
        owner = token_for("notshared")
        eva = token_for("eva")
        ok("projectCreate", {"input": {"name": "Garden", "key": "LOS", "visibility": "private"}}, token=owner)
        ok("labelCreate", {"key": "LOS", "input": {"name": "bug", "color": "#d33a2c"}}, token=owner)
        for fields in [
            {"title": "Fix the rain barrel tap", "category": "started", "labels": ["bug"], "assignee": "notshared"},
            {"title": "Plant tomatoes", "category": "unstarted"},
            {"title": "Buy seeds", "category": "done", "labels": ["bug"]},
        ]:
            ok("issueCreate", {"input": {"project": "LOS", **fields}}, token=owner)
        ok("projectCreate", {"input": {"name": "Surprise", "key": "SEC", "visibility": "private"}}, token=eva)
        ok("issueCreate", {"input": {"project": "SEC", "title": "Surprise party for Matus"}}, token=eva)
        # The owner may not read it: the tracker says only that there is none.
        code, _ = repos_ask(box, "trackerIssue", {"key": "SEC-1"}, token=owner)
        assert code == 404, code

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
        moved = ok("trackerIssue", {"key": "LOS-2"}, token=owner)
        assert moved["state"]["category"] == "started", moved

    if BEFORE:
        with subtest("the pictures: the same files before"):
            dav("Garden.paper", "${garden}")
            box.succeed("/run/current-system/specialisation/before/bin/switch-to-configuration test")
            laptop.succeed(f"office-embeds-shots {BASE} matus '{PASSWORD}' /tmp/shots/before --before >&2")
            laptop.copy_from_machine("/tmp/shots/before", "shots")
  '';
}
