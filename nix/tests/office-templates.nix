# nixos-test-vms config for the store's document templates
# (backend/src/store/templates.rs, admin-ui/app/src/store/templates-section.tsx)
# and the letter blocks LosOS Office places by the template's `letter:` keys
# (admin-ui/app/src/cloud/office/paper/letter.ts).
#
# A box with the real lososd, nginx, LosOS Login, LosOS Cloud and the built
# admin UI, and a laptop on the LAN with a browser. The owner opens the
# store's Templates view, adds the DIN 5008 letter, the Slovak thesis and
# the German invoice, and opens them in LosOS Office; then
#
#   * the box holds each template in the owner's files under
#     Templates/<region>/, byte for byte the checked-in copy;
#   * the letter's address block sits in the window the template names;
#   * no page is wider than a phone (report.json).
#
# `before`, a path to an earlier admin-ui/app, builds that UI instead, for
# the Before column: the store as it was, and the same three templates, put in
# the owner's files over WebDAV, opened in that UI's Office.
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  after = before == null;
  templates = ../../backend/src/store/templates;

  ui = import ./admin-ui-without-lab.nix (
    lososPkgs.losos-admin-ui.overrideAttrs (_: lib.optionalAttrs (!after) { src = before; })
  );

  inherit (import ./office-templates-plans.nix { inherit pkgs after; })
    plans
    din
    thesis
    invoice
    ;
in

pkgs.testers.nixosTest {
  name = if after then "losos-office-templates" else "losos-office-templates-before";

  nodes = {
    box = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/cloud.nix
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = ui;
        cloud.enable = true;
        git.enable = false;
      };
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    laptop = _: {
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
    import urllib.parse

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"
    AFTER = ${if after then "True" else "False"}

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("nginx.service")
    box.wait_for_unit("losos-cloud.service")
    laptop.wait_for_unit("multi-user.target")

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def capture(plan):
        try:
            laptop.succeed(
                f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
                f"--out /tmp/screens/{plan} --user matus --password '{PASSWORD}'",
                timeout=3600,
            )
        finally:
            laptop.copy_from_machine(f"/tmp/screens/{plan}", "")
        # The earlier UI's phone page does scroll sideways; that is in its picture.
        for seen in json.loads(laptop.succeed(f"cat /tmp/screens/{plan}/report.json")):
            assert not AFTER or seen["pageWidth"] <= seen["width"], f"{plan}: a page scrolls sideways: {seen}"

    with subtest("claim the box and sign in"):
        claim = json.dumps({"name": "matus", "password": PASSWORD})
        out = curl(
            f"-w '\\n%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
            f"-H 'Content-Type: application/json' -d '{claim}'"
        )
        body, code = out.rsplit("\n", 1)
        assert code == "200", (code, body)
        box.wait_for_unit("authelia-losos.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
        box.wait_until_succeeds("systemctl is-active authelia-losos.service")
        box.wait_for_open_port(9091)

    with subtest("the store lists the templates"):
        capture("store")

    if AFTER:
        with subtest("three templates added land in the owner's files, opened in Office"):
            capture("office")
    else:
        with subtest("the same three templates, put in over WebDAV, opened in Office"):
            dav = f"-f -u 'matus:{PASSWORD}' https://{BOX}/remote.php/webdav"
            curl(f"{dav}/Templates -X MKCOL")
            made = set()
            for folder, name, slug in [
                ("Germany", "${din}", "din-5008-form-b"),
                ("Slovakia", "${thesis}", "stn-iso-7144-thesis"),
                ("Germany", "${invoice}", "de-rechnung"),
            ]:
                if folder not in made:
                    curl(f"{dav}/Templates/{folder} -X MKCOL")
                    made.add(folder)
                laptop.copy_from_host("${templates}/" + slug + ".tmplt", f"/tmp/{slug}.tmplt")
                path = urllib.parse.quote(f"Templates/{folder}/{name}")
                curl(f"{dav}/{path} -T /tmp/{slug}.tmplt")
            capture("office")

    if AFTER:
        with subtest("the box holds each template as checked in"):
            for folder, name, slug in [
                ("Germany", "${din}", "din-5008-form-b"),
                ("Slovakia", "${thesis}", "stn-iso-7144-thesis"),
                ("Germany", "${invoice}", "de-rechnung"),
            ]:
                path = urllib.parse.quote(f"Templates/{folder}/{name}")
                got = curl(f"-f -u 'matus:{PASSWORD}' https://{BOX}/remote.php/webdav/{path}")
                want = box.succeed(f"cat ${templates}/{slug}.tmplt")
                assert got == want, (name, got[:200])
  '';
}
