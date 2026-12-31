# nixos-test-vms config for LosOS Diagrams (admin-ui/app/src/lab/,
# admin-ui/lab/core/) on a real box: lososd, nginx, LosOS Login and LosOS
# Cloud, with a laptop on the LAN whose browser takes the pull request's
# pictures (nix/tests/diagrams-plans.nix).
#
# The test asserts:
#
#   * `/lab/` answers 301 to `/diagrams/`, query kept, and `/diagrams/`
#     is the admin page, LAN-only like the rest of the admin surface;
#   * a `.canvas` file put in LosOS Cloud over WebDAV opens in Diagrams from
#     `?file=`, takes a new card, and the room writes it back: the file in
#     LosOS Cloud then has the card, and the keys from other tools it came
#     with;
#   * a packed `.canvasx` opens with its picture, and New diagram in LosOS
#     Cloud makes one (nix/tests/diagrams-packed.nix);
#   * the same file opens when it is picked in LosOS Cloud, and one that
#     is no diagram says so and is not written to;
#   * LosOS Cloud's own page lists the file, and the Diagrams dialog lists
#     the folder, both through the box's real API.
{ pkgs }:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  modules = ../../modules;
  inherit (import ./diagrams-common.nix { inherit pkgs; }) launch;
  drawn = import ./diagrams-plans.nix { inherit pkgs; };
  inherit (drawn) ready card opened;
  packed = import ./diagrams-packed.nix {
    inherit pkgs;
    inherit (lososPkgs) losos-ctl;
  };
  plans = drawn.plans // {
    from-cloud = import ./diagrams-from-cloud.nix { inherit pkgs; };
    packed = packed.plan;
  };
in

pkgs.testers.nixosTest {
  name = "losos-diagrams";

  nodes = {
    box = _: {
      imports = [
        (modules + "/options.nix")
        (modules + "/containers.nix")
        (modules + "/tls.nix")
        (modules + "/daemon.nix")
        (modules + "/identity.nix")
        (modules + "/cloud.nix")
      ];
      networking.hostName = "teambox";
      losos = {
        hostName = "teambox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = lososPkgs.losos-admin-ui;
        git.enable = false;
        cloud.enable = true;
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
      imports = [ screens.browser ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      environment.etc =
        lib.mapAttrs' (
          name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
        ) plans
        // {
          "losos-test/launch.canvas".source = launch;
          "losos-test/Label.canvasx".source = packed.package;
        };
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = ''
    import json
    import re

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"

    ${screens.handbookScript}

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    box.wait_for_unit("losos-cloud.service")
    laptop.wait_for_unit("multi-user.target")

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def sign_in(name, password):
        body = json.dumps({"username": name, "password": password})
        head = curl(
            f"-D - -o /dev/null https://{BOX}/auth/api/firstfactor "
            f"-H 'Content-Type: application/json' -d '{body}'"
        )
        m = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        assert m, f"no session cookie for {name}: {head}"
        return m.group(1)

    def capture(plan):
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
            f"--out /tmp/screens/{plan} --user juraj --password '{PASSWORD}'",
            timeout=2400,
        )

    with subtest("claim the box and sign in"):
        claim = json.dumps({"name": "juraj", "password": PASSWORD})
        laptop.wait_until_succeeds(
            f"curl -sfk https://{BOX}/api/setup/claim -H 'Host: {BOX}' | jq -e .ready", timeout=600
        )
        out = curl(
            f"-w '\\n%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
            f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}'"
        )
        body, code = out.rsplit("\n", 1)
        assert code == "200", (code, body)
        box.wait_for_unit("losos-login.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds("systemctl is-active losos-login.service")
        box.wait_for_open_port(9091)
        cookie = sign_in("juraj", PASSWORD)

    with subtest("/lab/ moves to /diagrams/, and /diagrams/ is the admin page"):
        moved = curl(f"-o /dev/null -w '%{{http_code}} %{{redirect_url}}' 'https://{BOX}/lab/?file=x'")
        assert moved == f"301 https://{BOX}/diagrams/?file=x", moved
        page = curl(f"-f https://{BOX}/diagrams/")
        assert '<div id="root">' in page, page[:300]
        policy = curl(f"-D - -o /dev/null https://{BOX}/diagrams/")
        assert "wasm-unsafe-eval" in policy, policy

    DAV = f"https://{BOX}/remote.php/webdav/"
    with subtest("a diagram from another tool goes into LosOS Cloud"):
        code = curl(f"-u 'juraj:{PASSWORD}' -X MKCOL -o /dev/null -w '%{{http_code}}' '{DAV}Diagrams'")
        assert code == "201", code
        for name in ["launch.canvas", "Label.canvasx"]:
            code = curl(
                f"-u 'juraj:{PASSWORD}' -T /etc/losos-test/{name} -o /dev/null -w '%{{http_code}}' "
                f"'{DAV}Diagrams/{name}'"
            )
            assert code in ("201", "204"), code
        laptop.succeed("printf '{ \"nodes\": [ { \"id\": ' > /tmp/torn.canvas")
        code = curl(f"-u 'juraj:{PASSWORD}' -T /tmp/torn.canvas -o /dev/null -w '%{{http_code}}' '{DAV}Diagrams/torn.canvas'")
        assert code in ("201", "204"), code

    with subtest("the pictures"):
        for plan in ${builtins.toJSON (builtins.attrNames plans)}:
            capture(plan)
        handbook_pictures(laptop, f"https://{BOX}", "juraj", PASSWORD, team=box, shots=[
            {"name": "diagrams", "path": "${opened}",
             "steps": ${builtins.toJSON (ready ++ [ (card "Install on lab-03") ])}, "settle": 1500},
        ])

    with subtest("the change made on the page is in LosOS Cloud, other tools' keys kept"):
        doc = json.loads(curl(f"-f -u 'juraj:{PASSWORD}' '{DAV}Diagrams/launch.canvas'"))
        texts = [n.get("text", "") for n in doc["nodes"]]
        assert "Ask Marek for a second USB stick" in texts, texts
        assert doc["x-board-plugin"] == {"lane": "this week"}, doc.get("x-board-plugin")
        nas = next(n for n in doc["nodes"] if n["id"] == "nas")
        assert nas["x-tasks-plugin"] == {"due": "2026-12-18"}, nas
        copied = next(n for n in doc["nodes"] if n["id"] == "copied")
        assert copied["styleAttributes"]["shape"] == "diamond", copied

    ${packed.check}

    with subtest("a file that cannot be read is left as it is"):
        curl(f"-f -u 'juraj:{PASSWORD}' -o /tmp/torn.after '{DAV}Diagrams/torn.canvas'")
        laptop.succeed("cmp /tmp/torn.canvas /tmp/torn.after")

    laptop.copy_from_machine("/tmp/screens", "")
  '';
}
