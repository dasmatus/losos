# nixos-test-vms config for the moving pixel field
# (admin-ui/app/src/components/pixel-field/): behind the first-run wizard,
# and behind the shell for a person who has picked no background, in the
# theme's ground and the person's own accent. Then a GIF of that person's
# own takes its place, over nginx's usual 10 MB too.
#
# A box with the real lososd and its plugins, nginx, LosOS Login and the
# built admin UI, and a laptop on the LAN with a browser. The browser takes
# its stills under prefers-reduced-motion, so each is the field's one still
# frame, the same on every run. The derivation's output holds the pictures
# the pull request shows; `before`, a path to an earlier checkout, boots
# that tree instead and takes the same pictures:
#
#   nix build --impure --expr '(import ./nix/tests/pixel-field {
#     pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
#     before = /path/to/main; })'
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  after = before == null;
  root = if after then ../../.. else before;
  lososPkgs = import (root + "/nix/packages.nix") { inherit pkgs; };
  screens = import ../screens { inherit pkgs; };
  ui = import ../admin-ui-without-lab.nix lososPkgs.losos-admin-ui;
  password = "Correct-Horse-Battery-9";

  plans = import ./plans.nix { inherit pkgs; };
in

pkgs.testers.nixosTest {
  name = if after then "losos-pixel-field" else "losos-pixel-field-before";

  nodes = {
    box =
      { lib, ... }:
      {
        imports = map (m: root + "/modules/${m}.nix") [
          "options"
          "containers"
          "tls"
          "daemon"
          "identity"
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
        environment.systemPackages = [ pkgs.curl ];
        environment.etc = lib.mapAttrs' (
          name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
        ) plans;
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = ''
    import json
    import re

    BOX = "192.168.1.1"
    PASSWORD = "${password}"
    AFTER = ${if after then "True" else "False"}

    box.start()
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    laptop.start()
    laptop.wait_for_unit("multi-user.target")

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def capture(name, user=None):
        who = f"--user {user} --password '{PASSWORD}'" if user else ""
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{name}.json "
            f"--out /tmp/screens/{name} {who}",
            timeout=2400,
        )
        for page in json.loads(laptop.succeed(f"cat /tmp/screens/{name}/report.json")):
            assert page["pageWidth"] <= page["width"], f"{name}: a page scrolls sideways: {page}"
            assert page["csp"] == [], f"{name}: the policy refused something: {page}"

    with subtest("the wizard, before anyone claims the box"):
        capture("wizard")

    with subtest("claim the box and sign in"):
        body = curl(
            f"-X POST https://{BOX}/api/setup/claim -H 'Host: {BOX}' "
            f"-H 'Content-Type: application/json' "
            f"-d '{json.dumps({'name': 'matus', 'password': PASSWORD})}'"
        )
        assert json.loads(body)["token"], body
        box.wait_for_unit("losos-login.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds("systemctl is-active losos-login.service")
        box.wait_for_open_port(9091)
        head = curl(
            f"-D - -o /dev/null https://{BOX}/auth/api/firstfactor -H 'Content-Type: application/json' "
            f"-d '{json.dumps({'username': 'matus', 'password': PASSWORD})}'"
        )
        m = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        assert m, head
        cookie = f"-H 'Cookie: {m.group(1)}'"

    with subtest("Matus has picked nothing: Pixels is behind his pages in both themes"):
        capture("look", "matus")
        if AFTER:
            look = json.loads(curl(f"{cookie} https://{BOX}/api/look"))
            assert look["background"] == {"kind": "shipped", "name": "pixels"}, look
            assert "pixels" in look["shipped"], look
            curl(f"-f -o /dev/null https://{BOX}/backgrounds/pixels.svg")
        capture("home", "matus")

    with subtest("his own colour is the field's colour too"):
        capture("accent", "matus")
        me = json.loads(curl(f"{cookie} https://{BOX}/api/me"))
        assert me["accent"] == "rose" and me["accentChosen"] is True, me

    if AFTER:
        with subtest("a GIF of his own takes its place, and one over 10 MB arrives whole"):
            capture("gif", "matus")
            look = json.loads(curl(f"{cookie} https://{BOX}/api/look"))
            assert look["background"]["contentType"] == "image/gif", look
            laptop.succeed("(printf GIF89a; head -c 12000000 /dev/zero) > /tmp/big.gif")
            url = f"https://{BOX}/api/look/background"
            put = f"-X PUT --data-binary @/tmp/big.gif -H 'Content-Type: image/gif' {url}"
            assert curl(f"-o /dev/null -w '%{{http_code}}' {put}") == "401"
            look = json.loads(curl(f"{cookie} {put}"))
            curl(f"-f {cookie} -o /tmp/got.gif 'https://{BOX}{look['background']['url']}'")
            laptop.succeed("cmp /tmp/big.gif /tmp/got.gif")
        with subtest("Plain, once picked, stays plain"):
            curl(f"-f {cookie} -X DELETE {url}")
            assert json.loads(curl(f"{cookie} https://{BOX}/api/look"))["background"] == {"kind": "none"}

    laptop.copy_from_machine("/tmp/screens", "")
  '';
}
