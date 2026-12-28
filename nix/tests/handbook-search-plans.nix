# What nix/tests/handbook.nix photographs of the handbook's search: the web
# UI's popup, opened by the sidebar's button and, on a phone, by the one in
# the drawer. `before` takes the same pictures of the field it replaced.
{ pkgs, before }:

let
  link = "[data-slot=drawer-content] a[href$='/search'], [data-slot=drawer-content] a[href$='/search/']";
  sidebar = if before then ".navbar__search-input" else "[data-slot=sidebar] button[aria-keyshortcuts]";
  drawer = if before then link else "[data-slot=drawer-content] button[aria-keyshortcuts]";
  # The page called "Backup and erase" comes first, by its name. Before, a
  # phone's search was the search page.
  popupAnswer = "dialog[open] [role=option][aria-selected=true]:has-text('Backup and erase')";

  search = open: answered: {
    name = "search";
    path = "/handbook/manual/pictures/";
    settle = 1500;
    waitFor.selector = "html[data-hb-ready]";
    steps =
      # Under TCG a click before the page stands still never lands.
      [ { sleep = 3000; } ]
      ++ open
      ++ [
        { type = "backup"; }
        {
          waitFor.selector = if before then answered else popupAnswer;
          timeout = 180000;
        }
      ];
  };
  focused = selector: [ { waitFor.selector = if before then selector else "dialog[open] input:focus"; } ];

  plan =
    name: width: height: open: answered:
    pkgs.writeText "${name}.json" (
      builtins.toJSON {
        variants = map (scheme: {
          suffix = "${scheme}-${name}";
          colorScheme = scheme;
          inherit width height;
        }) [
          "light"
          "dark"
        ];
        shots = [ (search open answered) ];
      }
    );
in
{
  searchPlan = plan "desktop" 1280 900 (
    [ { click.selector = sidebar; } ] ++ focused ".navbar__search-input:focus"
  ) "[class*=dropdownMenu] [class*=suggestion]";
  searchPhonePlan = plan "phone" 390 844 (
    [
      { click.selector = "[data-slot=bottom-nav] button"; }
      { waitFor.selector = "[data-slot=drawer-content]"; }
      { sleep = 1500; }
      { click.selector = drawer; }
    ]
    ++ focused "[class*=searchQueryInput]:focus"
  ) "[class*=searchResultItem]";
}
