# What nix/tests/deployed.nix photographs. `after` false is a box from before
# the Store listed its services: the same pages, without what is not there.
{ pkgs, after }:

let
  inherit (pkgs) lib;
  plan = name: attrs: pkgs.writeText "plan-${name}.json" (builtins.toJSON ({ width = 1280; height = 900; } // attrs));
  id = name: { selector = "[data-testid=${name}]"; };
  look = name: path: steps: {
    inherit name path steps;
    waitFor = { selector = "main h1"; };
  };
  settled = { sleep = 2500; };
  # The Compose file of the service that does not work, from its row.
  edit = [
    { click = { role = "link"; name = "Edit the Compose file of Grafana"; }; }
    { waitFor = id "compose-editor"; }
    settled
  ];
  write = text: [
    { click = { selector = ".cm-content"; }; }
    { press = "Control+a"; }
    { press = "Delete"; }
    { fill = { label = "Compose file"; value = text; }; }
  ];
  file = more: ''
    x-losos:
      port: 3333
    services:
      service:
        image: losos-graphs:latest
  '' + more;
  pinned = lib.optional after { waitFor = { role = "link"; name = "Jellyfin"; }; };
  # Without a script: the service's page as a link, and its pin in the sidebar.
  linked = lib.optionals after [
    { waitFor.selector = "main a[href^='http://192.168.1.1:3']:visible"; }
    { waitFor.selector = "a[title=Jellyfin][href^='http://192.168.1.1:3']:visible"; }
  ];
in
{
  # The click that pins the service, and what the sidebar holds then.
  pin = plan "pin" {
    shots = [
      (look "pin" "/apps" [
        { waitFor = id "box-apps"; }
        { click = { role = "button"; name = "Pin Jellyfin"; }; }
        { waitFor = { role = "button"; name = "Unpin Jellyfin"; }; }
      ])
    ];
  };
  pages = plan "pages" {
    variants = [
      { suffix = "light"; colorScheme = "light"; }
      { suffix = "dark"; colorScheme = "dark"; }
    ];
    shots = [
      (look "store" "/apps" ([ settled ] ++ pinned))
      (look "installed" "/apps?view=installed" ([ settled ] ++ pinned))
      (look "overview" "/" ([ settled ] ++ pinned))
    ];
  };
  phone = plan "phone" {
    variants = [ { suffix = "phone"; colorScheme = "light"; width = 390; height = 844; } ];
    shots = [
      (look "store" "/apps" [ settled ])
      (look "installed" "/apps?view=installed" [ settled ])
    ];
  };
  basic = plan "basic" {
    script = false;
    shots = [
      ((look "store" "/basic/apps" ([ { stay = true; } ] ++ linked)) // { live = true; })
      ((look "installed" "/basic/apps?view=installed" ([ { stay = true; } ] ++ linked)) // { live = true; })
    ];
  };
}
// lib.optionalAttrs after {
  mend = plan "mend" {
    shots = [
      (look "broken" "/apps" edit)
      (look "refused" "/apps" (edit ++ write (file "    privileged: true\n") ++ [ { waitFor = id "compose-refused"; } settled ]))
      (look "mended" "/apps" (
        edit
        ++ write (file "")
        ++ [
          { sleep = 3000; }
          { click = id "compose-save"; }
          { waitFor.selector = "[data-toast][data-tone=success]"; }
        ]
      ))
    ];
  };
  # Dark, and the last version that ran is offered.
  worked = plan "worked" {
    variants = [
      { suffix = "dark"; colorScheme = "dark"; }
      { suffix = "phone"; colorScheme = "light"; width = 390; height = 844; }
    ];
    shots = [ (look "worked" "/apps" (edit ++ [ { waitFor = { role = "button"; name = "Load the version that worked"; }; } { waitFor = id "compose-failed"; } ])) ];
  };
  why = plan "why" {
    shots = [
      (look "why" "/apps" [
        { waitFor = id "box-apps"; }
        { hover = { selector = "td.max-sm\\:hidden [data-state=failed]"; }; }
        { sleep = 1500; }
      ])
    ];
  };
}
