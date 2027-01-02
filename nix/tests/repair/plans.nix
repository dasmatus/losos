# What nix/tests/repair.nix photographs. `after` false is a box from before
# there were repairs: the same pages, without what is not there.
{ pkgs, after }:

let
  inherit (pkgs) lib;
  plan = name: attrs: pkgs.writeText "plan-${name}.json" (builtins.toJSON ({ width = 1280; height = 900; } // attrs));
  id = name: { selector = "[data-testid=${name}]"; };
  look = name: path: steps: {
    inherit name path steps;
    waitFor = { selector = "main h1"; };
  };
  variants = [
    { suffix = "light"; colorScheme = "light"; }
    { suffix = "dark"; colorScheme = "dark"; }
  ];
  settled = { sleep = 2500; };
  button = lib.optional after { waitFor = { role = "button"; name = "Repair Notes"; }; };
  switches = lib.optional after { scroll = id "ai-repairs"; };
in
{
  broken = plan "broken" {
    inherit variants;
    shots = [ (look "broken" "/apps" ([ { waitFor = id "box-apps"; } settled ] ++ button)) ];
  };
  settings = plan "settings" {
    inherit variants;
    shots = [ (look "settings" "/settings/ai" ([ { waitFor = id "ai-pane"; } settled ] ++ switches)) ];
  };
}
// lib.optionalAttrs after {
  project = plan "project" {
    inherit variants;
    shots = [ (look "project" "/apps" [ { waitFor = id "repairs"; } settled { scroll = id "repairs"; } ]) ];
  };
  press = plan "press" {
    shots = [
      (look "press" "/apps" (button ++ [
        { click = { role = "button"; name = "Repair Notes"; }; }
        { waitFor = { role = "button"; name = "Repairing…"; }; }
      ]))
    ];
  };
  history = plan "history" {
    inherit variants;
    fullPage = true;
    shots = [ (look "history" "/apps" [ { waitFor = id "repairs"; } settled { scroll = id "repairs"; } ]) ];
  };
  phone = plan "phone" {
    variants = [ { suffix = "phone"; colorScheme = "light"; width = 390; height = 844; } ];
    shots = [
      (look "history" "/apps" [ { waitFor = id "repairs"; } settled { scroll = id "repairs"; } ])
      (look "settings" "/settings/ai" [ { waitFor = id "ai-repairs"; } settled { scroll = id "ai-repairs"; } ])
    ];
  };
}
