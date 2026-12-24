# nixos-test-vms config for LosOS Login, the box's own sign-in service
# (modules/login.nix).
#
# A box with the real admin UI behind losos-login, and a laptop with a
# browser on the LAN. It checks that losos-login waits for the claim, nginx
# sends /auth/ and its question before every /api/ request to it, the page
# signs a person in without JavaScript, a wrong password and a form from
# another site are refused, a made-up `Remote-User` is dropped, the terminal's
# token opens a session of its own (the LosOS app), and signing out
# ends one. The pictures of /auth/ land in the output's `shots`.
{ pkgs }:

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
    UNIT = "losos-login.service"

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

    with subtest("the people file is LosOS Login's to read"):
        group = box.succeed(f"stat -c %G {PEOPLE}").strip()
        assert group == "losos-login", group

    with subtest("the page signs in without JavaScript"):
        page = curl(f"https://{BOX}/auth/")
        # The form is plain HTML; the scripts are the passkey button's and
        # the pixel field's, both files of the box.
        assert 'method="post" action="/auth/"' in page, page
        scripts = ['<script src="/auth/passkey.js" defer>', '<script src="/auth/field.js" defer>']
        assert re.findall(r"<script[^>]*>", page) == scripts, page
        for path in ["field.js", "pixels.svg"]:
            assert status(f"https://{BOX}/auth/{path}") == "200", path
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

    with subtest("the terminal's token opens a session, and only a live one"):
        oidc = f"https://{BOX}/auth/api/oidc"
        ask = "-d client_id=losos-tui --data-urlencode 'scope=openid profile'"
        code = json.loads(curl(f"-f {oidc}/device-authorization {ask}"))
        curl(
            f"-f -o /dev/null https://{BOX}/auth/device -H 'Cookie: {cookie}'"
            f" -H 'Sec-Fetch-Site: same-origin' -d user_code={code['user_code']} -d verdict=approve"
        )
        grant = "--data-urlencode grant_type=urn:ietf:params:oauth:grant-type:device_code"
        poll = f"-d client_id=losos-tui -d device_code={code['device_code']} {grant}"
        token = json.loads(curl(f"-f {oidc}/token {poll}"))["access_token"]
        head = curl(f"-D - -o /dev/null -X POST {oidc}/session -H 'Authorization: Bearer {token}'")
        found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        assert found and found.group(1) != cookie, head
        me = json.loads(curl(f"-f https://{BOX}/api/me -H 'Cookie: {found.group(1)}'"))
        assert me["name"] == "matus", me
        for bearer in ["", "losos_at_made-up", token + "x"]:
            refused = status(f"-X POST {oidc}/session -H 'Authorization: Bearer {bearer}'")
            assert refused == "401", (bearer, refused)

    with subtest("the terminal's token signs the companion in, and nothing else"):
        swap = "--data-urlencode grant_type=urn:ietf:params:oauth:grant-type:token-exchange"
        ask = f"{swap} -d subject_token={token} {oidc}/token"
        got = json.loads(curl(f"-f -d client_id=losos-companion {ask}"))
        assert got["access_token"] != token and got["refresh_token"], got.keys()
        assert status(f"-d client_id=losos-backups {ask}") == "400"

    with subtest("only the LosOS app is told to make space for its window buttons"):
        page = f"-D - -o /dev/null https://{BOX}/"
        for kind in ["page", "left", "both", "system"]:
            head = curl(f"-A 'Mozilla/5.0 LosOSApp/0.1.0 ({kind})' {page}")
            assert f"losos_app={kind};" in head, head
        assert "losos_app" not in curl(f"-A 'Mozilla/5.0' {page}")

    with subtest("signing out ends the session"):
        curl(f"-f -X POST https://{BOX}/auth/api/logout -H 'Cookie: {cookie}'")
        assert status(f"https://{BOX}/api/me -H 'Cookie: {cookie}'") == "401"

    with subtest("pictures of the sign-in page"):
        laptop.succeed(f"losos-capture --base https://{BOX} --plan ${plan} --out /tmp/shots")
        laptop.copy_from_machine("/tmp/shots", "")
  '';
}
