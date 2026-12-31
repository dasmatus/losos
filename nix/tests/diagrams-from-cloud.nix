# The pictures nix/tests/diagrams.nix takes of a diagram picked in LosOS
# Cloud, the way a person gets there: from another page to Cloud, to its
# folder, to the file. The same way leads to a file that is no diagram.
# Uploading the file once more asks what to do with the one already there.
{ pkgs }:

let
  file = name: { selector = "[data-entry=\"${name}\"] a[href]"; };
  cloud.selector = "nav a[href^=\"/cloud\"]";
  folder = [
    { sleep = 5000; }
    { hover = cloud; }
    { sleep = 5000; }
    { click = cloud; }
    { click = file "Diagrams"; }
    { waitFor = file "launch.canvas"; }
  ];
  # The pointer rests on the link first, which is when the page behind it
  # is started.
  pick = name: [
    { hover = file name; }
    { sleep = 3000; }
    { click = file name; }
  ];
in
pkgs.writeText "plan-from-cloud.json" (
  builtins.toJSON {
    width = 1440;
    height = 900;
    shots = [
      {
        name = "picked";
        path = "/settings/about";
        steps =
          folder
          ++ pick "launch.canvas"
          ++ [ { waitFor.selector = "[data-testid=diagram] [data-node][aria-label=\"Install on lab-03\"]"; } ];
        settle = 1500;
      }
      {
        name = "unreadable";
        path = "/settings/about";
        steps = folder ++ pick "torn.canvas" ++ [ { waitFor.selector = "[data-testid=unopened]"; } ];
        settle = 1500;
      }
      {
        name = "upload-asks";
        path = "/cloud/files/Diagrams";
        steps = [
          { waitFor = file "launch.canvas"; }
          {
            upload = {
              selector = "input[data-upload]";
              file = "/etc/losos-test/launch.canvas";
            };
          }
          { waitFor.selector = "[data-uploads] button:text-is(\"Skip\")"; }
        ];
        settle = 800;
      }
    ];
  }
)
