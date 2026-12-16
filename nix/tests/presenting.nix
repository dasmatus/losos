# nixos-test-vms config for presentation mode
# (admin-ui/app/src/lib/presenting.ts, styles/presenting.css).
#
# A box with the real lososd, nginx, LosOS Login and the built admin UI, and
# a laptop on the LAN with a browser. On Your account the laptop types an
# email address and a new password, then presses Alt+Shift+H, the keys a
# person reaches for before sharing their screen. The pictures in the
# derivation's output are the ones the pull request shows:
#
#   account  the two fields after the keys: bars with no text painted,
#            and the mark beside the bell
#   menu     the person's menu with Presentation mode and its keys
#
# `before`, a path to an earlier admin-ui/app, builds that UI instead and
# takes the same pictures with the same keys pressed, for the Before column:
#
#   nix build --impure --expr '(import ./nix/tests/presenting.nix {
#     pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
#     before = /path/to/main/admin-ui/app; })'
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

  accountReady = {
    role = "heading";
    name = "Your account";
  };
  mark = {
    selector = "[data-testid=presenting-mark]";
  };
  # What only the change can show; nothing before it to wait for.
  sees = steps: lib.optionals after steps;

  plan = pkgs.writeText "plan-desktop.json" (
    builtins.toJSON {
      width = 1280;
      height = 900;
      shots = [
        {
          name = "account";
          path = "/settings/account";
          waitFor = accountReady;
          steps = [
            {
              fill = {
                label = "Email address";
                value = "jana.horvathova@example.org";
              };
            }
            {
              fill = {
                label = "New password";
                value = "Correct-Horse-Battery-9";
              };
            }
            { press = "Alt+Shift+KeyH"; }
            { sleep = 400; }
          ]
          ++ sees [ { waitFor = mark; } ];
        }
        {
          name = "menu";
          path = "/settings/account";
          waitFor = accountReady;
          steps = [
            { click.selector = "[data-testid=signed-in-as]"; }
            { sleep = 600; }
          ]
          ++ sees [ { waitFor.selector = "[data-testid=presenting-switch]"; } ];
        }
      ];
    }
  );
in

pkgs.testers.nixosTest {
  name = if after then "losos-presenting" else "losos-presenting-before";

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
        environment.systemPackages = [ pkgs.curl ];
        environment.etc."losos-test/plan-desktop.json".source = plan;
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = ''
    import json

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    laptop.wait_for_unit("multi-user.target")

    with subtest("claim the box and sign in"):
        claim = json.dumps({"name": "matus", "password": PASSWORD})
        out = laptop.succeed(
            f"curl -sk -w '\\n%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
            f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}'"
        )
        body, code = out.rsplit("\n", 1)
        assert code == "200", (code, body)
        box.wait_for_unit("authelia-losos.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
        box.wait_until_succeeds("systemctl is-active authelia-losos.service")
        box.wait_for_open_port(9091)

    with subtest("Alt+Shift+H paints the secrets as bars"):
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-desktop.json "
            f"--out /tmp/screens/desktop --user matus --password '{PASSWORD}'",
            timeout=1800,
        )

    laptop.copy_from_machine("/tmp/screens", "")
  '';
}
