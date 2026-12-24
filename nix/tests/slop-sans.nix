# nixos-test-vms config for the web UI's typeface (nix/slop-sans,
# modules/slop-sans.nix, admin-ui/app/src/styles/type.css) on a real box
# with LosOS Login and LosOS Cloud, read from a laptop on the LAN:
#
#   * nginx serves each weight under /assets/, to a sandboxed frame too, and
#     under /auth/fonts/ for the sign-in page, whose policy allows it;
#   * no other file is opened to other origins;
#   * the pictures: the sign-in page, the Overview, Settings and a note with
#     a stock phrase in it, light and dark, in the derivation's output.
#
# `before`, a path to an earlier checkout, builds that tree's box instead
# and only takes the pictures:
#
#   nix build --impure --expr '(import ./nix/tests/slop-sans.nix {
#     pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
#     before = /path/to/main; })'
{
  pkgs,
  before ? null,
}:
let
  inherit (pkgs) lib;
  after = before == null;
  tree = if after then ../.. else before;
  lososPkgs = import (tree + "/nix/packages.nix") { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };

  shot = name: path: waitFor: {
    inherit name path waitFor;
    steps = [ { sleep = 1500; } ];
  };
  heading = name: {
    role = "heading";
    inherit name;
  };
  plan =
    shots:
    pkgs.writeText "plan.json" (
      builtins.toJSON {
        width = 1280;
        height = 800;
        variants = [
          {
            suffix = "light";
            colorScheme = "light";
            dpr = 2;
          }
          {
            suffix = "dark";
            colorScheme = "dark";
            dpr = 2;
          }
        ];
        inherit shots;
      }
    );
  plans = {
    signed-out = plan [ (shot "sign-in" "/auth/" { selector = "input[name=username]"; }) ];
    signed-in = plan [
      (shot "overview" "/" { selector = "[data-testid=overview-greeting]"; })
      (shot "storage" "/storage" (heading "Storage"))
      (shot "security" "/settings/security" (heading "Security"))
      (shot "note" "/cloud/notes?vault=Notes&note=Ideas.md" { selector = ".note-body h1"; })
    ];
  };
  note = pkgs.writeText "Ideas.md" ''
    # Ideas for the talk

    The box keeps your files at home. Let that sink in.

    It's not just a box, it's your own cloud.

    Bring the **demo box** and two network cables.
  '';
in
pkgs.testers.nixosTest {
  name = if after then "losos-slop-sans" else "losos-slop-sans-before";

  nodes = {
    box = {
      imports = map (name: tree + "/modules/${name}.nix") [
        "options"
        "containers"
        "tls"
        "daemon"
        "identity"
        "cloud"
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = import (tree + "/nix/tests/admin-ui-without-lab.nix") lososPkgs.losos-admin-ui;
        cloud.enable = true;
        git.enable = false;
      };
      systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];
      virtualisation = {
        memorySize = 2048;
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

    BASE = "https://192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"

    box.succeed("true")
    laptop.succeed("true")
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("losos-cloud.service")
    box.wait_for_open_port(443)

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    with subtest("claim the box"):
        claim = json.dumps({"name": "matus", "password": PASSWORD})
        curl(
            f"-f -X POST {BASE}/api/setup/claim -H 'Host: 192.168.1.1' "
            f"-H 'Content-Type: application/json' -d '{claim}'"
        )
        box.wait_for_unit("losos-login.service")
        box.wait_for_open_port(9091)

    ${lib.optionalString after ''
      with subtest("each weight is served where a page asks for it"):
          for weight in (400, 500, 600):
              name = f"slop-sans-3.1-{weight}.woff2"
              frame = curl(f"-f -D - -o /tmp/a -H 'Origin: null' {BASE}/assets/{name}").lower()
              assert "content-type: font/woff2" in frame, frame
              assert "access-control-allow-origin: *" in frame, frame
              curl(f"-f -o /tmp/b {BASE}/auth/fonts/{name}")
              laptop.succeed("cmp /tmp/a /tmp/b && test $(stat -c %s /tmp/a) -gt 100000")

      with subtest("no other file is open to other origins"):
          for path in ("/", "/theme-boot.js", "/auth/fonts/../../index.html"):
              seen = curl(f"--path-as-is -D - -o /dev/null -H 'Origin: null' '{BASE}{path}'").lower()
              assert "access-control-allow-origin" not in seen, (path, seen)

      with subtest("the sign-in page may load it"):
          page = curl(f"-f -D - -o /dev/null {BASE}/auth/").lower()
          assert "font-src 'self'" in page, page
    ''}
    with subtest("the pictures"):
        dav = f"-f -u 'matus:{PASSWORD}' {BASE}/remote.php/webdav"
        laptop.wait_until_succeeds(f"curl -sk -X PROPFIND -H 'Depth: 0' {dav}/", timeout=300)
        laptop.execute(f"curl -sk -X MKCOL {dav}/Notes")
        curl(f"-T ${note} {dav}/Notes/Ideas.md")
        for plan, who in (("signed-out", ""), ("signed-in", f"--user matus --password '{PASSWORD}'")):
            path = {"signed-out": "${plans.signed-out}", "signed-in": "${plans.signed-in}"}[plan]
            laptop.succeed(
                f"losos-capture --base {BASE} --plan {path} --out /tmp/screens/{plan} {who}",
                timeout=1800,
            )
            report = laptop.succeed(f"cat /tmp/screens/{plan}/report.json")
            assert "font-src" not in report, report
        laptop.copy_from_machine("/tmp/screens", "")
  '';
}
