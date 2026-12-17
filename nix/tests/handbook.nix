# nixos-test-vms config for the handbook's layout on a box.
#
# A box serves its handbook at /handbook/ (modules/containers.nix) and a
# laptop on the LAN photographs it the way design.nix photographs the admin
# pages: light and dark, at a desktop's width and at a phone's (390 px),
# with the phone's navigation open, and once more on a phone with
# JavaScript off. It asserts what a person would notice first:
#
#   * no page is wider than the window, which would make it scroll sideways;
#   * the handbook's policy (handbookCsp) refuses nothing the pages load;
#   * the sidebar is the web UI's (data-slot=sidebar) on every page, and a
#     phone gets the bottom bar and its drawer;
#   * anchors other pages link to stay where they were.
#
# With `handbook` (losos-handbook built from the branch this one is based
# on) the same box serves that one instead and takes only the pictures,
# for a pull request's Before column:
#
#   nix build --impure --expr '(import ./nix/tests/handbook.nix {
#     pkgs = import <nixpkgs> {}; handbook = /nix/store/…-losos-handbook-0.1.0; })'
#
# Nothing but nginx runs on the box: lososd's API is a stub, as in
# front-vhost.nix, because the handbook is static files.
{
  pkgs,
  handbook ? null,
}:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  before = handbook != null;

  pages = [
    {
      name = "landing";
      path = "/handbook/";
    }
    {
      name = "chapter";
      path = "/handbook/category/getting-started/";
    }
    {
      name = "table";
      path = "/handbook/reference/addresses-and-ports/";
    }
    {
      name = "page";
      path = "/handbook/manual/pictures/";
    }
  ];

  # The phone's way to every page: the web UI's bottom bar opens its drawer
  # (More). Only the new layout has it; the old one's menu button would not
  # take a click from Playwright under TCG, so a Before run skips it.
  drawer = {
    name = "drawer";
    path = "/handbook/manual/pictures/";
    settle = 1000;
    waitFor.selector = "html[data-hb-ready]";
    steps = [
      # The bar settles after React runs; under TCG a click too early
      # waits on an element Playwright never sees standing still.
      { sleep = 3000; }
      { click.selector = "[data-slot=bottom-nav] button"; }
      { waitFor.selector = "[data-slot=drawer-content]"; }
    ];
  };

  variant = suffix: scheme: width: height: {
    inherit suffix width height;
    colorScheme = scheme;
  };

  plan = pkgs.writeText "plan.json" (
    builtins.toJSON {
      variants = [
        (variant "light-desktop" "light" 1280 900)
        (variant "dark-desktop" "dark" 1280 900)
        (variant "light-phone" "light" 390 844)
        (variant "dark-phone" "dark" 390 844)
      ];
      # Once React has run (Layout sets data-hb-ready): a phone's bottom
      # bar comes with it, and TCG can take longer than the network does.
      shots = map (
        page:
        {
          settle = 1000;
        }
        // pkgs.lib.optionalAttrs (!before) { waitFor.selector = "html[data-hb-ready]"; }
        // page
      ) pages;
    }
  );

  phonePlan = pkgs.writeText "phone-plan.json" (
    builtins.toJSON {
      variants = [
        (variant "light-phone" "light" 390 844)
        (variant "dark-phone" "dark" 390 844)
      ];
      shots = [ drawer ];
    }
  );

  # JavaScript off: what a browser without it is served.
  plainPlan = pkgs.writeText "plain-plan.json" (
    builtins.toJSON {
      script = false;
      variants = [
        ((variant "plain-phone" "light" 390 844) // { script = false; })
        ((variant "plain-desktop" "light" 1280 900) // { script = false; })
      ];
      shots = [
        {
          name = "page";
          path = "/handbook/manual/pictures/";
        }
      ];
    }
  );
in

pkgs.testers.nixosTest {
  name = "losos-handbook";

  nodes = {
    box =
      { config, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/containers.nix
        ];
        losos = {
          hostName = "mattbox";
          identity.enable = false;
          backend.package = null;
          admin = {
            enable = true;
            ui = lososPkgs.losos-admin-ui;
            handbook = if before then handbook else lososPkgs.losos-handbook;
          };
        };
        # lososd's loopback API, which nothing here calls.
        services.nginx.virtualHosts.stub-lososd = {
          listen = [
            {
              addr = "127.0.0.1";
              port = config.losos.admin.apiPort;
            }
          ];
          locations."/".extraConfig = ''return 200 "stub-lososd\n";'';
        };
        virtualisation = {
          memorySize = 1024;
          cores = 2;
        };
      };
    laptop = screens.browser;
  };

  testScript = ''
    import json

    BEFORE = ${if before then "True" else "False"}
    BASE = "http://192.168.1.1"

    start_all()
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(80)
    laptop.wait_for_unit("multi-user.target")

    with subtest("the handbook answers on the LAN"):
        laptop.succeed(f"curl -sf {BASE}/handbook/ -o /dev/null")
        page = laptop.succeed(f"curl -sf {BASE}/handbook/manual/moderation/")
        # The admin UI and the pictures page link to this one.
        assert 'id="a-report-about-a-child"' in page, "anchor a-report-about-a-child is gone"

    def capture(plan, out):
        laptop.succeed(
            f"losos-capture --base {BASE} --plan {plan} --out /tmp/{out} >&2",
            timeout=3600,
        )
        report = json.loads(laptop.succeed(f"cat /tmp/{out}/report.json"))
        # The shared folder outlives a run; an old copy would nest this one.
        laptop.succeed(f"rm -rf /tmp/shared/{out}")
        laptop.copy_from_machine(f"/tmp/{out}", "")
        return report

    reports = []
    with subtest("every page, light and dark, desktop and phone"):
        reports += capture("${plan}", "pages")
    if not BEFORE:
        with subtest("the phone's navigation"):
            reports += capture("${phonePlan}", "drawer")
    with subtest("a phone without JavaScript"):
        reports += capture("${plainPlan}", "plain")

    if not BEFORE:
        with subtest("nothing scrolls sideways and the policy refuses nothing"):
            for r in reports:
                assert r["pageWidth"] <= r["width"], f"{r['name']} is {r['pageWidth']}px wide"
                assert not r["csp"], f"{r['name']}: refused {r['csp']}"

        with subtest("the frame is the web UI's"):
            for path in ["/handbook/", "/handbook/reference/addresses-and-ports/"]:
                html = laptop.succeed(f"curl -sf {BASE}{path}")
                assert 'data-slot="sidebar"' in html, f"{path}: no web UI sidebar"
  '';
}
