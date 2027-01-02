# The pictures nix/tests/diagrams.nix takes of LosOS Diagrams on a real box,
# as plans for losos-capture (nix/tests/screens/capture.ts): the canvas with
# a diagram from LosOS Cloud, a selection, the tool bar's menus, a
# template, cards in Markdown and with @ tags, in light, dark, on a phone
# and in Slovak.
{ pkgs }:

let
  # The page has drawn once the canvas is there.
  ready = [ { waitFor.selector = "[data-testid=diagram]"; } ];
  card = label: { waitFor.selector = "[data-testid=diagram] [data-node][aria-label=\"${label}\"]"; };
  # A new, empty diagram.
  fresh = [
    { click.selector = "[data-testid=file-menu]"; }
    { click.selector = "[data-testid=file-new]"; }
    { gone.selector = "[data-testid=diagram] [data-node]"; }
  ];
  # A card of the tool bar's, placed in the middle and written.
  write = tool: words: [
    { click.selector = "[data-testid=${tool}]"; }
    { click.selector = "[data-testid=diagram-wrap]"; }
    {
      fill = {
        label = "Card text, in Markdown";
        value = words;
      };
    }
  ];
  opened = "/diagrams?file=Diagrams%2Flaunch.canvas";
  fromCloud = {
    name = "from-cloud";
    path = opened;
    steps = ready ++ [ (card "Install on lab-03") ];
    settle = 1500;
  };
  template = key: [
    { click.selector = "[data-testid=tool-template]"; }
    { click.selector = "[data-testid=template-${key}]"; }
    { click.selector = "[data-testid=diagram-wrap]"; }
    { press = "Shift+1"; }
  ];

  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1440;
          height = 900;
        }
        // attrs
      )
    );
in
{
  inherit ready card opened;
  plans = {
    light = plan "light" {
      shots = [
        fromCloud
        {
          name = "network";
          path = "/diagrams";
          steps = ready ++ fresh ++ template "network";
          settle = 1000;
        }
        {
          name = "selected";
          path = opened;
          steps = ready ++ [
            (card "Disk unlocked?")
            { click.selector = "[data-testid=diagram] [data-node][aria-label=\"Disk unlocked?\"]"; }
            { waitFor.selector = "[data-testid=size-tag]"; }
          ];
          settle = 800;
        }
        {
          name = "group-selected";
          path = opened;
          steps = ready ++ [
            { click.selector = "[data-group-label]"; }
            { waitFor.selector = "[data-testid=size-tag]"; }
          ];
          settle = 800;
        }
        {
          name = "saved-to-cloud";
          path = opened;
          steps =
            ready
            ++ [
              (card "Install on lab-03")
              { waitFor.selector = "[data-testid=live-people]"; }
            ]
            ++ write "tool-note" "Ask Marek for a second USB stick"
            ++ [
              { press = "Escape"; }
              { press = "Control+s"; }
              { waitText = "Changes are saved as you make them"; }
            ];
        }
        {
          name = "cloud-dialog";
          path = "/diagrams";
          steps = ready ++ [
            { click.selector = "[data-testid=file-menu]"; }
            { click.selector = "[data-testid=cloud-open]"; }
            {
              click = {
                role = "button";
                name = "Diagrams";
              };
            }
            {
              waitFor = {
                role = "button";
                name = "launch.canvas";
              };
            }
          ];
        }
        {
          name = "shapes";
          path = "/diagrams";
          steps = ready ++ [
            { click.selector = "[data-testid=tool-shape]"; }
            { waitFor.selector = "[data-testid=shape-diamond]"; }
          ];
        }
        {
          name = "template";
          path = "/diagrams";
          steps = ready ++ fresh ++ template "architecture";
          settle = 1000;
        }
        {
          name = "markdown";
          path = "/diagrams";
          steps =
            ready
            ++ fresh
            ++ write "tool-text" "# Release notes\n\n- [x] the diagram editor\n- [x] files in LosOS Cloud\n- [ ] the film\n\n**Friday**, see [the handbook](https://losos.dasmat.us)"
            ++ [
              { press = "Escape"; }
              (card "Release notes")
            ];
        }
        {
          name = "mention-picker";
          path = "/diagrams";
          steps =
            ready
            ++ fresh
            ++ write "tool-text" "Plan in @la"
            ++ [ { waitFor.selector = "[data-testid=mention-option][data-kind=file]"; } ];
        }
        {
          name = "mentions";
          path = "/diagrams";
          steps =
            ready
            ++ fresh
            ++ write "tool-text" "@juraj films it\n[@launch.canvas](/diagrams?file=Diagrams%2Flaunch.canvas)"
            ++ [
              { press = "Escape"; }
              { press = "Shift+1"; }
              { waitFor.selector = "[data-testid=mention-chip][data-kind=person]"; }
              { waitFor.selector = "[data-testid=mention-chip][data-kind=file]"; }
            ];
        }
        {
          name = "machines";
          path = "/diagrams";
          steps = ready ++ [
            { click.selector = "[data-testid=tool-machine]"; }
            { waitFor.selector = "[data-testid=machine-new]"; }
          ];
        }
        {
          name = "cloud-folder";
          path = "/cloud/files/Diagrams";
          waitFor.text = "launch.canvas";
        }
      ];
    };
    dark = plan "dark" {
      colorScheme = "dark";
      shots = [ fromCloud ];
    };
    phone = plan "phone" {
      width = 390;
      height = 844;
      shots = [ fromCloud ];
    };
    sk = plan "sk" {
      locale = "sk-SK";
      shots = [ fromCloud ];
    };
  };
}
