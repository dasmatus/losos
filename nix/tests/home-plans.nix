# What nix/tests/home.nix photographs, as losos-capture plans
# (screens/capture.ts): the Overview three ways, without JavaScript, and a
# quick message to Eva sent from it.
{ pkgs }:

let
  desk = "[data-desk=boards] li";
  shot =
    name: extra:
    {
      inherit name;
      path = "/";
      settle = 1500;
      waitFor.selector = desk;
    }
    // extra;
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
  overview = pkgs.writeText "home-plan.json" (plan looks [ (shot "home" { }) ]);
  noScript = pkgs.writeText "home-nojs-plan.json" (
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
          waitFor.selector = "[data-desk=files]";
        }
      ]
  );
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
  inherit overview noScript message;
}
