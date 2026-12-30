# nixos-test-vms config for the first run without JavaScript
# (backend/plugins/basic/src/setup/, modules/basic-setup.nix).
#
# Two boxes nobody owns, each set up from an empty browser with JavaScript
# off, one over https and one over plain http. What is asserted:
#
#   * every way into the box (`/`, a page, the sign-in page) leads to setup
#     while nobody owns it, on both schemes;
#   * https: the claim signs the owner in to the box's real LosOS Login as
#     well, so nothing is typed twice, and the spare key leaves the browser;
#   * http: setup starts with the certificate to download, without its
#     fingerprint, which only the box's screen shows, and ends on the spare
#     key;
#   * the desktop waits behind the last card, out of reach, and "Let's go"
#     ends setup; a second browser on a box with an owner is sent to sign in;
#   * no page carries a script or trips the policy, and none scrolls
#     sideways, in light and dark, on a phone, in Slovak and German.
#
# result/shots/ holds the pull request's pictures. `before`, a path to an
# earlier checkout, boots that box and takes what such a browser saw there.
{
  pkgs,
  before ? null,
}:

let
  after = before == null;
  tree = if after then ../.. else before;
  lososPkgs = import (tree + "/nix/packages.nix") { inherit pkgs; };
  # Without the Diagrams page, whose WebAssembly takes longer than the test.
  ui = import (tree + "/nix/tests/admin-ui-without-lab.nix") lososPkgs.losos-admin-ui;

  browsers = pkgs.playwright-driver.browsers.override {
    withFirefox = false;
    withWebkit = false;
  };
  fonts = import ./fonts.nix { inherit pkgs; };

  box = _: {
    imports = map (name: tree + "/modules/${name}.nix") [
      "options"
      "containers"
      "tls"
      "setup"
      "daemon"
      "identity"
      "cloud"
      # The option document, which setup asks about the TPM.
      "config-repo"
    ];
    networking.hostName = "mattbox";
    losos = {
      hostName = "mattbox";
      backend.package = lososPkgs.losos-ctl;
      backend.plugins = lososPkgs.losos-plugins;
      admin.ui = ui;
      cloud.enable = true;
      git.enable = false;
    };
    # modules/apps/ sets it on a full box, and this one has no apps.
    systemd.services.lososd.environment.LOSOS_TRAEFIK_URL = "http://127.0.0.1:8089";
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      diskSize = 4096;
    };
  };
in

pkgs.testers.nixosTest {
  name = "losos-setup-no-js";

  nodes = {
    encrypted = box;
    plain = box;
  };

  testScript = ''
    import json
    import os
    import subprocess

    OUT = os.environ.get("out", os.getcwd())
    SHOTS = f"{OUT}/shots"
    os.makedirs(SHOTS, exist_ok=True)

    ENV = dict(os.environ)
    ENV.update({
        "PLAYWRIGHT_BROWSERS_PATH": "${browsers}",
        "PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS": "true",
        "FONTCONFIG_FILE": "${fonts}",
        "HOME": os.environ.get("TMPDIR", "/tmp"),
        "LOSOS_PLAYWRIGHT": "${pkgs.playwright-driver}/index.mjs",
    })


    def boot(machine, http, https):
        machine.start()
        machine.wait_for_unit("lososd.service")
        machine.wait_for_unit("nginx.service")
        machine.wait_for_open_port(443)
        machine.wait_until_succeeds("curl -fsS localhost:8082/api/health")
        machine.forward_port(host_port=http, guest_port=80)
        machine.forward_port(host_port=https, guest_port=443)
        claim = json.loads(machine.succeed("curl -fsS localhost:8082/api/setup/claim"))
        assert claim["claimed"] is False, claim


    def walk(scheme, http, https):
        plan = {
            "scheme": scheme, "host": "mattbox.local", "out": SHOTS,
            "http": http, "https": https,
            "before": ${if after then "False" else "True"},
        }
        run = subprocess.run(
            ["${pkgs.bun}/bin/bun", "${./setup-no-js-browser.ts}", json.dumps(plan)],
            env=ENV, capture_output=True, text=True, timeout=3600,
        )
        print(run.stdout)
        print(run.stderr)
        assert run.returncode == 0, "the browser run failed"
        return json.loads(run.stdout.strip().splitlines()[-1])


    def clean(seen):
        assert seen["complaints"] == [], seen["complaints"]
        for page in seen["pages"]:
            assert page["scripts"] == 0 and page["inline"] == 0, page
            assert page["wide"] <= page["window"], page


    boot(encrypted, 18080, 18443)
    with subtest("https: from an empty browser to the desktop, signed in, nothing typed twice"):
        seen = walk("https", 18080, 18443)
  ''
  + pkgs.lib.optionalString after ''
        clean(seen)
        assert all(to.endswith("/basic/setup") for to in seen["ways"]), seen["ways"]
        assert seen["asked"] == 0, "the last step asked for the password again"
        assert len(seen["key"]) == 64, seen
        assert "losos_spare" not in seen["cookies"], seen["cookies"]
        assert "losos_session" in seen["cookies"], seen["cookies"]
        assert "signed in as matus" in seen["card"], seen["card"]
        people = json.loads(encrypted.succeed("cat /var/lib/losos-identity/users.yml"))
        assert "matus" in people["users"], people
        encrypted.succeed("systemctl is-active losos-login.service")
        assert "/basic/sign-in" in seen["stranger"], seen["stranger"]
  ''
  + ''
    encrypted.shutdown()

    boot(plain, 18081, 18444)
  ''
  + pkgs.lib.optionalString after ''
        with subtest("a page on somebody else's name cannot take the box"):
            form = "do=password&username=mallory&new-password=Correct-Horse-9&confirm-password=Correct-Horse-9"
            ways = [("/api/basic/setup", "mattbox.local", 404), ("/api/basic/setup", "evil.example", 404), ("/basic/setup", "evil.example", 400)]
            for path, name, least in ways:
                said = subprocess.run(
                    ["${pkgs.curl}/bin/curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", "-H", f"Host: {name}",
                     "-H", "X-Losos-Basic-Host: 127.0.0.1", "-d", form, f"http://127.0.0.1:18081{path}"],
                    capture_output=True, text=True, timeout=600,
                ).stdout
                assert int(said) >= least, (path, name, said)
            claim = json.loads(plain.succeed("curl -fsS localhost:8082/api/setup/claim"))
            assert claim["claimed"] is False, claim

  ''
  + ''
    with subtest("http: the certificate first, and the spare key last"):
        seen = walk("http", 18081, 18444)
  ''
  + pkgs.lib.optionalString after ''
        clean(seen)
        assert all("/basic/setup" in to for to in seen["ways"]), seen["ways"]
        state = json.loads(plain.succeed("cat /var/lib/losos-setup/state.json"))
        assert state["certificate"]["fingerprintDisplay"] not in seen["trust"], "only the box's own screen can vouch for the certificate"
        import urllib.request

        # As the browser asks for it, from outside the box.
        link = urllib.request.Request(f"http://127.0.0.1:18081{seen['certificate']}", headers={"Host": "mattbox.local"})
        certificate = urllib.request.urlopen(link, timeout=60).read().decode()
        assert "BEGIN CERTIFICATE" in certificate, certificate[:80]
        assert seen["cookies"]["losos_spare"] == seen["key"], seen["cookies"]
        assert "spare key" in seen["card"], seen["card"]
        assert "Sign in" in seen["card"].splitlines(), seen["card"]
        assert seen["stranger"].startswith("https://"), seen["stranger"]
  '';
}
