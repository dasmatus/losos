# nixos-test-vms config for LosOS Login's own sign-in service
# (modules/login.nix, losos.identity.engine = "losos-login").
#
# A box with the real admin UI behind losos-login in Authelia's place, and a
# laptop with a browser on the LAN. It checks what the engine switch
# promises: losos-login waits for the claim, nginx sends /auth/ and its
# question before every /api/ request to it, the page signs a person in
# without JavaScript, a wrong password and a form from another site are
# refused, a made-up `Remote-User` is dropped, and signing out ends the
# session. Authelia and its Redis do not run.
#
# `engine` picks the program, so the same box with "authelia" shows the
# page it replaces; the pictures of /auth/ land in the output's `shots`.
{
  pkgs,
  engine ? "losos-login",
}:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  plan = pkgs.writeText "login-plan.json" (
    builtins.toJSON {
      width = 1280;
      height = 800;
      variants = [
        {
          suffix = "dark-desktop";
          colorScheme = "dark";
          hideCaret = true;
        }
        {
          suffix = "light-desktop";
          colorScheme = "light";
          hideCaret = true;
        }
        {
          suffix = "dark-phone";
          colorScheme = "dark";
          width = 390;
          height = 844;
          hideCaret = true;
        }
      ];
      shots = [
        {
          name = "sign-in";
          path = "/auth/";
          waitFor.role = "heading";
          waitFor.name = "Sign in";
        }
      ];
    }
  );
in
pkgs.testers.nixosTest {
  name = "losos-login";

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
          admin.ui = lososPkgs.losos-admin-ui;
          git.enable = false;
          identity.engine = engine;
        };
        systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];
        virtualisation = {
          memorySize = 1536;
          cores = 2;
          vlans = [ 1 ];
        };
      };

    laptop = {
      imports = [ screens.browser ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = ''
    import json
    import re

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"
    PEOPLE = "/var/lib/losos-identity/users.yml"
    NEW = "${engine}" == "losos-login"
    UNIT = "losos-login.service" if NEW else "authelia-losos.service"

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def status(args):
        return curl(f"-o /dev/null -w '%{{http_code}}' {args}").strip()

    with subtest("before the claim there is nobody to sign in"):
        box.fail(f"test -e {PEOPLE}")
        box.fail(f"systemctl is-active {UNIT}")

    with subtest("the claim makes the owner and starts the sign-in"):
        body = json.dumps({"name": "matus", "password": PASSWORD})
        curl(
            f"-f https://{BOX}/api/setup/claim -H 'Host: {BOX}'"
            f" -H 'Content-Type: application/json' -d '{body}'"
        )
        box.wait_for_unit(UNIT)
        box.wait_for_open_port(9091)
        laptop.wait_until_succeeds(f"curl -sf http://{BOX}/auth/api/health", timeout=120)

    if NEW:
        with subtest("Authelia and its Redis are not there"):
            box.fail("systemctl cat authelia-losos.service")
            box.fail("systemctl cat redis-losos-login.service")
            group = box.succeed(f"stat -c %G {PEOPLE}").strip()
            assert group == "losos-login", group

        with subtest("the page signs in without JavaScript"):
            page = curl(f"https://{BOX}/auth/")
            # The form is plain HTML; the only script is the passkey button's.
            assert 'method="post" action="/auth/"' in page, page
            assert re.findall(r"<script[^>]*>", page) in ([], ['<script src="/auth/passkey.js" defer>']), page
            assert status(f"https://{BOX}/api/me") == "401"
            form = f"--data-urlencode username=matus --data-urlencode password={PASSWORD}"
            head = curl(
                f"-D - -o /dev/null https://{BOX}/auth/ -H 'Origin: https://{BOX}' {form}"
                " --data-urlencode rd=https://192.168.1.1/settings/account"
            )
            assert re.search(r"(?m)^HTTP/\S+ 303", head), head
            assert re.search(r"(?im)^location: https://192\.168\.1\.1/settings/account", head), head
            found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
            assert found, head
            cookie = found.group(1)
            me = json.loads(curl(f"-f https://{BOX}/api/me -H 'Cookie: {cookie}'"))
            assert me["name"] == "matus" and me["admin"] is True, me

        with subtest("a wrong password, a foreign form and a made-up person are refused"):
            wrong = "--data-urlencode username=matus --data-urlencode password=Not-It-123"
            assert status(f"https://{BOX}/auth/ -H 'Origin: https://{BOX}' {wrong}") == "401"
            assert status(f"https://{BOX}/auth/ -H 'Origin: https://evil.example' {form}") == "403"
            assert status(f"https://{BOX}/api/me -H 'Remote-User: matus'") == "401"

        with subtest("signing out ends the session"):
            curl(f"-f -X POST https://{BOX}/auth/api/logout -H 'Cookie: {cookie}'")
            assert status(f"https://{BOX}/api/me -H 'Cookie: {cookie}'") == "401"

    with subtest("pictures of the sign-in page"):
        laptop.succeed(f"losos-capture --base https://{BOX} --plan ${plan} --out /tmp/shots")
        laptop.copy_from_machine("/tmp/shots", "")
  '';
}
