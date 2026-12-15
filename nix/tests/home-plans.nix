# What nix/tests/home.nix photographs, as losos-capture plans
# (screens/capture.ts): the Overview three ways, without JavaScript, and a
# quick message to Eva sent from it.
{ pkgs }:

let
  desk = "[data-desk=boards] li";
  shotOn =
    ready: name: extra:
    {
      inherit name;
      path = "/";
      settle = 1500;
      waitFor.selector = ready;
    }
    // extra;
  shot = shotOn desk;
  plan =
    variants: shots:
    builtins.toJSON {
      width = 1280;
      height = 800;
      inherit variants shots;
    };
  looks = [
    {
      suffix = "light-desktop";
      colorScheme = "light";
      hideCaret = true;
    }
    {
      suffix = "dark-desktop";
      colorScheme = "dark";
      hideCaret = true;
    }
    {
      suffix = "light-phone";
      colorScheme = "light";
      width = 390;
      height = 844;
      hideCaret = true;
    }
  ];
  overviewOn =
    ready: settle:
    pkgs.writeText "home-plan.json" (plan looks [ (shotOn ready "home" { inherit settle; }) ]);
  # main's Overview has no desk cards: wait for its box name and let the tiles settle.
  overview = overviewOn desk 1500;
  overviewBefore = overviewOn "[data-testid=overview-box-name]" 5000;
  noScriptOn =
    ready:
    pkgs.writeText "home-nojs-plan.json" (
      plan
        [
          {
            suffix = "no-js";
            colorScheme = "light";
            script = false;
          }
        ]
        [
          {
            name = "home";
            path = "/";
            settle = 800;
            waitFor.selector = ready;
          }
        ]
    );
  noScript = noScriptOn "[data-desk=files]";
  noScriptBefore = noScriptOn "h1";
  message = pkgs.writeText "home-message-plan.json" (
    plan
      [
        {
          suffix = "light-desktop";
          colorScheme = "light";
          hideCaret = true;
        }
      ]
      [
        (shot "message" {
          # Chat keeps its sync request open, so the network never goes quiet.
          live = true;
          steps = [
            {
              fill = {
                label = "Message";
                value = "Lunch at one?";
              };
            }
            {
              click = {
                role = "button";
                name = "Send";
              };
            }
            {
              waitFor.text = "Lunch at one?";
              timeout = 900000;
            }
            { sleep = 5000; }
          ];
        })
      ]
  );
in
{
  inherit
    overview
    overviewBefore
    noScript
    noScriptBefore
    message
    ;
}
