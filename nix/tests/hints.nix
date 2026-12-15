# nixos-test-vms config for the explanations that open at the cursor.
#
# A box with the real lososd, nginx, LosOS Login and the built admin UI, and
# a laptop on the LAN that photographs the pages whose explanations moved
# out of grey text: each page as it loads, then with the mouse resting on a
# title, which opens its explanation beside the cursor. The no-JS pages get
# the same two pictures. Screenshots leave the cursor itself out, so the
# salmon pointer is asserted in the admin UI's browser checks instead.
#
# `lososPkgs` lets the same run photograph another build of the packages,
# for a pull request's Before column. With `hovers = false` it takes only
# the pages as they load, which an older build without hints can do too.
{
  pkgs,
  lososPkgs ? import ../packages.nix { inherit pkgs; },
  hovers ? true,
}:

let
  screens = import ./screens { inherit pkgs; };

  # A page, and the title whose explanation the second picture opens.
  pages = [
    {
      name = "account";
      path = "/settings/account";
      wait.role = "heading";
      wait.name = "Password";
      hover.selector = "h2[aria-describedby]:text-is('Password')";
    }
    {
      name = "security";
      path = "/settings/security";
      wait.role = "heading";
      wait.name = "Security";
      hover.selector = "h1[aria-describedby]";
    }
    {
      name = "problems";
      path = "/settings/problems";
      wait.role = "heading";
      wait.name = "Problems";
      hover.selector = "[data-slot=item-title][aria-describedby], p[aria-describedby]";
    }
  ];
  basicPages = [
    {
      name = "basic-problems";
      path = "/basic/settings/problems";
      hover.selector = "[data-basic-hint]";
    }
  ];

  shot = page: extra: {
    inherit (page) name path;
    settle = 800;
    steps = (if page ? wait then [ { waitFor = page.wait; } ] else [ ]) ++ extra;
  };
  hovered =
    page:
    shot page [
      { inherit (page) hover; }
      { sleep = 600; }
    ]
    // {
      name = "${page.name}-hint";
    };
  plan =
    script: list:
    pkgs.writeText "hints-plan.json" (
      builtins.toJSON {
        inherit script;
        width = 1280;
        height = 800;
        shots = map (p: shot p [ ]) list ++ (if hovers then map hovered list else [ ]);
      }
    );
in

pkgs.testers.nixosTest {
  name = "losos-hints";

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

    laptop =
      { ... }:
      {
        imports = [ screens.browser ];
        environment = {
          systemPackages = [ pkgs.curl ];
          etc."losos-test/plan.json".source = plan true pages;
          etc."losos-test/basic-plan.json".source = plan false basicPages;
        };
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = ''
    import json

    BOX = "192.168.1.1"
    PASSWORD = "Correct-Horse-Battery-9"

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    box.wait_for_open_port(8082)
    laptop.wait_for_unit("multi-user.target")

    with subtest("claim the box"):
        claim = json.dumps({"name": "matus", "password": PASSWORD})
        # lososd can answer 502 for a while after boot under TCG: ask again.
        laptop.wait_until_succeeds(
            f"test \"$(curl -sk -o /dev/null -w '%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
            f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}')\" = 200",
            timeout=900,
        )
        box.wait_for_unit("authelia-losos.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
        box.wait_until_succeeds("systemctl is-active authelia-losos.service")
        box.wait_for_open_port(9091)

    def capture(plan, out):
        print(laptop.succeed(
            f"losos-capture --base https://{BOX} --plan {plan} "
            f"--out {out} --user matus --password '{PASSWORD}'",
            timeout=3600,
        ))

    with subtest("the pages, and the explanations at the cursor"):
        capture("/etc/losos-test/plan.json", "/tmp/shots")
        capture("/etc/losos-test/basic-plan.json", "/tmp/shots")
        laptop.copy_from_machine("/tmp/shots", "")
  '';
}
