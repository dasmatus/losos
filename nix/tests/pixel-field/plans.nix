# The laptop's plans for nix/tests/pixel-field: what it opens, in which
# themes, and the steps on the way (nix/tests/screens/capture.ts).
{ pkgs, after }:

let
  inherit (pkgs) lib;
  sel = selector: { inherit selector; };
  both = [
    {
      suffix = "light";
      colorScheme = "light";
    }
    {
      suffix = "dark";
      colorScheme = "dark";
    }
  ];
  home = name: {
    inherit name;
    path = "/";
    waitFor = sel "[data-testid=signed-in-as]";
    settle = 2000;
  };
  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1280;
          height = 800;
          variants = both;
        }
        // attrs
      )
    );

  plans = {
    # The box out of the carton: the wizard's first step.
    wizard = plan "wizard" {
      shots = [
        {
          name = "wizard";
          path = "/";
          waitFor = sel "[data-testid=wizard]";
          settle = 2000;
        }
      ];
    };
    # Matus picks Pixels (before: the pane as it was, with no Pixels).
    look = plan "look" {
      variants = [ (builtins.head both) ];
      shots = [
        (
          {
            name = "look";
            path = "/settings/look";
            waitFor = {
              role = "radiogroup";
              name = "Your background";
            };
          }
          // (
            if after then
              {
                steps = [
                  {
                    click = {
                      role = "radio";
                      name = "Pixels";
                    };
                  }
                  { waitText = "Background set."; }
                  { sleep = 2000; }
                ];
              }
            else
              { settle = 2000; }
          )
        )
      ];
    };
    home = plan "home" { shots = [ (home "home") ]; };
    # Matus picks Rose as his colour on his profile, then goes home.
    accent = plan "accent" {
      variants = [ (lib.last both) ];
      shots = [
        {
          name = "account";
          path = "/settings/account";
          waitFor = sel "[data-testid=profile-save]";
          steps = [
            { click = sel "[data-testid=profile-accent][data-accent=rose]"; }
            { click = sel "[data-testid=profile-save]"; }
            { waitText = "Profile saved"; }
          ];
        }
        (home "home-rose")
      ];
    };
  };
in
plans
