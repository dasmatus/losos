# What nix/tests/store-pages.nix photographs: every page of the Store at two
# sizes, and its dialogs. `after` false is a box from before the pages were
# redrawn, whose sections and buttons had other names.
{ pkgs, after }:

let
  inherit (pkgs) lib;
  plan = name: attrs: pkgs.writeText "plan-${name}.json" (builtins.toJSON ({ width = 1280; height = 900; } // attrs));
  id = name: { selector = "[data-testid=${name}]"; };
  first = row: button: { selector = "[data-testid=${row}] [data-testid=${button}]"; };
  views = [
    "installed"
    "mcp"
    "services"
    "automation"
    "files"
    "media"
    "skills"
    "templates"
    "sharing"
  ];
  # An old page asks every source again, one after the other.
  slowly = { sleep = if after then 1500 else 60000; };
  shot = name: view: steps: {
    inherit name;
    path = "/apps" + lib.optionalString (view != null) "?view=${view}";
    waitFor = id "store-shelf";
    steps = [ slowly ] ++ steps;
  };
  basicShot = view: {
    name = if view == null then "store" else view;
    path = "/basic/apps" + lib.optionalString (view != null) "?view=${view}";
    waitFor = { selector = "main h1"; };
    # The page reloads itself while the box reads a source again, so the
    # network is never quiet and a slow picture would be cut short.
    live = true;
    steps = [ { stay = true; } ];
  };
  desktop = [
    { suffix = "light"; colorScheme = "light"; }
    { suffix = "dark"; colorScheme = "dark"; }
  ];
  dialogs =
    if after then
      [
        (shot "dialog-addon" "mcp" [ { click = first "store-item" "store-install"; } { waitFor = id "store-install-dialog"; } ])
        (shot "dialog-service" "services" [ { click = first "store-item" "store-install"; } { waitFor = id "store-service-dialog"; } ])
        (shot "dialog-repository" "skills" [ { click = id "store-skills-add"; } { waitFor = id "store-skills-dialog"; } ])
        (shot "dialog-share" "sharing" [ { click = id "store-share-new"; } { waitFor = id "store-share-config"; } ])
      ]
    else
      [
        (shot "dialog-addon" "mcp" [ { click = first "store-mcp" "store-mcps-install"; } { waitFor = id "store-mcps-dialog"; } ])
        (shot "dialog-service" "services" [ { click = first "store-service" "store-service-install"; } { waitFor = id "store-service-install-dialog"; } ])
      ];
in
{
  look = plan "look" {
    shots = [
      {
        name = "look";
        path = "/settings/look";
        waitFor = { role = "radiogroup"; name = "Your background"; };
        steps = [
          { click = { role = "radio"; name = "Pixels"; }; }
          { waitText = "Background set."; }
        ];
      }
    ];
  };
  # Three seconds after the page opens, before anything is read.
  first = plan "first" {
    shots = [ ((shot "first-look" "skills" [ ]) // { live = true; steps = [ ]; settle = 3000; }) ];
  };
  pages = plan "pages" {
    variants = desktop;
    shots = [ (shot "store" null [ ]) ] ++ map (view: shot view view [ ]) views;
  };
  phone = plan "phone" {
    variants = [ { suffix = "phone"; colorScheme = "light"; width = 390; height = 844; } ];
    shots = [ (shot "store" null [ ]) ] ++ map (view: shot view view [ ]) [ "mcp" "skills" "installed" "sharing" ];
  };
  dialogs = plan "dialogs" { shots = dialogs; };
  # The same pages for a browser with JavaScript off.
  basic = plan "basic" {
    script = false;
    shots = map basicShot ([ null ] ++ lib.optionals after views);
  };
  basic-dialog = plan "basic-dialog" {
    script = false;
    shots = [
      ((basicShot "services") // {
        name = "install";
        steps = [ { click = first "store-item" "store-install"; } { waitFor = id "store-install-dialog"; } ];
      })
    ];
  };
}
