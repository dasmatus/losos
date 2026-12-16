# What nix/tests/handbook.nix photographs: the pages, at a desktop's and a
# phone's width in light and dark, the phone's navigation drawer, and a
# phone with JavaScript off. `before` drops what only the new layout has.
{ pkgs, before }:

let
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
{
  inherit plan phonePlan plainPlan;
}
