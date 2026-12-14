# nixos-test-vms config for the add-on gate on the Apps pane
# (admin-ui/app/src/store/shelf.tsx, backend/plugins/gate).
#
# A box with the real lososd, nginx, LosOS Login and the built admin UI, and
# a laptop on the LAN with a browser. Community add-ons (MCP servers) install
# and run only over a primary or tertiary connection to an edge. The test
# writes the edge path file lososd reads and asserts what the owner sees:
#
#   * no edge: the Apps pane says why add-ons are off, and the API refuses
#     an install with 409 and reason noEdge;
#   * a secondary path (a local edge gateway): the same, reason
#     secondaryPath;
#   * a tertiary path: no notice, and the install is taken.
#
# The laptop's pictures are the ones the pull request shows: the
# derivation's output holds them, one folder per plan.
#
# `before`, a path to an earlier admin-ui/app, builds that UI instead and
# only takes the pictures, for the Before column.
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  after = before == null;

  ui = import ./admin-ui-without-lab.nix (
    lososPkgs.losos-admin-ui.overrideAttrs (_: lib.optionalAttrs (!after) { src = before; })
  );

  appsReady = {
    role = "heading";
    name = "Apps";
  };
  notice = {
    selector = "[data-testid=store-mcps-gate]";
  };

  shot = name: steps: {
    inherit name steps;
    path = "/apps";
    waitFor = appsReady;
  };

  plan =
    name: shots:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON {
        width = 1280;
        height = 900;
        inherit shots;
      }
    );

  settle = [ { sleep = 1500; } ];
  plans = {
    no-edge = plan "no-edge" [
      (shot "apps" ((lib.optionals after [ { waitFor = notice; } ]) ++ settle))
    ];
    secondary = plan "secondary" [
      (shot "apps" ((lib.optionals after [ { waitFor = notice; } ]) ++ settle))
    ];
    tertiary = plan "tertiary" [
      (shot "apps" ((lib.optionals after [ { absent = notice; } ]) ++ settle))
    ];
  };
in

pkgs.testers.nixosTest {
  name = if after then "losos-store-gate" else "losos-store-gate-before";

  nodes = {
    box =
      { lib, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/containers.nix
          ../../modules/tls.nix
          ../../modules/daemon.nix
          ../../modules/identity.nix
        ];
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          git.enable = false;
        };
        systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];
        virtualisation = {
          memorySize = 1536;
          cores = 2;
          vlans = [ 1 ];
        };
      };

    laptop =
      { ... }:
      {
        imports = [ screens.browser ];
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        environment.etc = lib.mapAttrs' (
          name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
        ) plans;
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = ''
    import json

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"
    AFTER = ${if after then "True" else "False"}
    TOKEN = [""]

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    laptop.wait_for_unit("multi-user.target")

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def capture(plan):
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
            f"--out /tmp/screens/{plan} --user matus --password '{PASSWORD}'",
            timeout=1800,
        )

    def edge(tier):
        box.succeed("mkdir -p /run/losos && rm -f /run/losos/edge-path.env /run/losos/edge-none")
        if tier is None:
            box.succeed("touch /run/losos/edge-none")
        else:
            box.succeed(
                "printf 'LOSOS_EDGE_PATH_URL=https://edge.example\\n"
                f"LOSOS_EDGE_PATH_TIER={tier}\\n' > /run/losos/edge-path.env"
            )

    def api(method, path, body=None):
        data = f"-H 'Content-Type: application/json' -d '{json.dumps(body)}'" if body else ""
        out = box.succeed(
            f"curl -s -w '\\n%{{http_code}}' -X {method} http://127.0.0.1:8082{path} "
            f"-H 'Authorization: Bearer {TOKEN[0]}' {data}"
        )
        text, code = out.rsplit("\n", 1)
        return int(code), (json.loads(text) if text.strip() else None)

    with subtest("claim the box and sign in"):
        claim = json.dumps({"name": "matus", "password": PASSWORD})
        out = curl(
            f"-w '\\n%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
            f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}'"
        )
        body, code = out.rsplit("\n", 1)
        assert code == "200", (code, body)
        TOKEN[0] = json.loads(body)["token"]
        box.wait_for_unit("authelia-losos.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
        box.wait_until_succeeds("systemctl is-active authelia-losos.service")
        box.wait_for_open_port(9091)

    def install_first_mcp():
        code, listing = api("GET", "/api/store/mcps")
        assert code == 200, (code, listing)
        item = listing["items"][0]
        return listing, api("POST", "/api/store/install", {"itemId": item["id"], "target": "box"})

    with subtest("no edge: add-ons are off and the notice says why"):
        edge(None)
        if AFTER:
            listing, (code, out) = install_first_mcp()
            assert listing["gate"]["open"] is False, listing["gate"]
            assert listing["gate"]["reason"] == "noEdge", listing["gate"]
            assert code == 409 and out["reason"] == "noEdge", (code, out)
        capture("no-edge")

    with subtest("a local edge gateway is not enough"):
        edge("secondary")
        if AFTER:
            listing, (code, out) = install_first_mcp()
            assert listing["gate"]["reason"] == "secondaryPath", listing["gate"]
            assert code == 409 and out["reason"] == "secondaryPath", (code, out)
        capture("secondary")

    with subtest("a tertiary path opens add-ons"):
        edge("tertiary")
        if AFTER:
            listing, (code, out) = install_first_mcp()
            assert listing["gate"]["open"] is True, listing["gate"]
            assert code == 200, (code, out)
        capture("tertiary")

    laptop.copy_from_machine("/tmp/screens", "")
  '';
}
