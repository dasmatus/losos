# The laptop's plans for nix/tests/pixel-field: what it opens, in which
# themes, and the steps on the way (nix/tests/screens/capture.ts).
{ pkgs }:

let
  # A GIF of slow colour, as somebody might upload.
  gif = pkgs.runCommand "drift.gif" { nativeBuildInputs = [ pkgs.ffmpeg-headless ]; } ''
    ffmpeg -nostdin -loglevel error -bitexact -f lavfi \
      -i gradients=s=960x600:c0=0x12355b:c1=0xd72638:c2=0xf5a623:n=3:seed=7:d=2:r=10:speed=0.05 \
      -vf "split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse" -f gif $out
  '';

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
    # The pane before Matus picks anything.
    look = plan "look" {
      variants = [ (builtins.head both) ];
      shots = [
        {
          name = "look";
          path = "/settings/look";
          waitFor = {
            role = "radiogroup";
            name = "Your background";
          };
          settle = 2000;
        }
      ];
    };
    home = plan "home" { shots = [ (home "home") ]; };
    # He uploads a GIF. The stills are under reduced motion, so they hold its
    # first frame.
    gif = plan "gif" {
      shots = [
        {
          name = "look-gif";
          path = "/settings/look";
          waitFor = {
            role = "radiogroup";
            name = "Your background";
          };
          steps = [
            {
              upload = {
                selector = "[data-testid=background-file]";
                file = "${gif}";
              };
            }
            { waitText = "Background set."; }
            { sleep = 4500; }
          ];
        }
        (home "home-gif")
      ];
    };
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
