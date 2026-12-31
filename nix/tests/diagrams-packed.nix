# The packed diagram of nix/tests/diagrams.nix: a .canvasx made by
# `losos-office --pack` from a .canvas and the picture beside it, its pictures
# for the pull request, and what the box must answer about it.
{ pkgs, losos-ctl }:

let
  picture = ../../admin-ui/themes/brand/salmon-128.png;
  text = id: words: x: {
    inherit id x;
    type = "text";
    text = words;
    y = 280;
    width = 300;
    height = 120;
  };
  canvas = pkgs.writeText "Label.canvas" (
    builtins.toJSON {
      nodes = [
        {
          id = "salmon";
          type = "file";
          file = "salmon.png";
          x = 0;
          y = 0;
          width = 300;
          height = 230;
        }
        (text "front" "**Front of the box**\nthe salmon, then the name" 0)
        (text "back" "**Back of the box**\nserial number and address" 380)
      ];
      edges = [
        {
          id = "turn";
          fromNode = "front";
          fromSide = "right";
          toNode = "back";
          toSide = "left";
        }
      ];
    }
  );
  opened = "/diagrams?file=Diagrams%2FLabel.canvasx";
  ready = {
    waitFor.selector = "[data-testid=diagram]";
  };
in
{
  package = pkgs.runCommand "Label.canvasx" { nativeBuildInputs = [ pkgs.xz ]; } ''
    cp ${picture} salmon.png
    cp ${canvas} Label.canvas
    ${losos-ctl}/bin/losos-office --pack Label.canvas
    cp Label.canvasx $out
  '';

  plan = pkgs.writeText "plan-packed.json" (
    builtins.toJSON {
      width = 1440;
      height = 900;
      shots = [
        {
          name = "packed";
          path = opened;
          steps = [
            ready
            {
              waitFor.selector = "img.dg-file-img[src*='/office/media/']";
              timeout = 180000;
            }
          ];
          settle = 1500;
        }
        {
          name = "file-menu";
          path = "/diagrams?file=Diagrams%2Flaunch.canvas";
          steps = [
            ready
            { waitFor.selector = "[data-node][aria-label='Install on lab-03']"; }
            { click.selector = "[data-testid=file-menu]"; }
            { waitFor.selector = "[data-testid=file-download-plain]"; }
          ];
          settle = 800;
        }
        {
          name = "new-menu";
          path = "/cloud/files/Diagrams";
          waitFor.selector = "[data-entry='Label.canvasx']";
          steps = [
            { click.selector = "[data-new=menu]"; }
          ];
          settle = 800;
        }
        {
          name = "new-diagram";
          path = "/cloud/files/Diagrams";
          waitFor.selector = "[data-entry='Label.canvasx']";
          steps = [
            { click.selector = "[data-new=menu]"; }
            {
              click = {
                role = "menuitem";
                name = "New diagram";
              };
            }
            ready
          ];
          settle = 1500;
        }
      ];
    }
  );

  # Run once the pictures are taken.
  check = ''
    with subtest("a packed diagram opens, and a new one is packed"):
        laptop.succeed(f"curl -sfk -u 'juraj:{PASSWORD}' '{DAV}Diagrams/Untitled%20diagram.canvasx' -o /tmp/new.canvasx")
        members = laptop.succeed("tar -tJf /tmp/new.canvasx").split()
        assert members == ["mimetype", "manifest.json", "document.canvas"], members
        read = json.loads(curl(f"-f -b '{cookie}' 'https://{BOX}/cloud/api/files/content?path=Diagrams/Label.canvasx&unpack=1'"))
        assert read["nodes"][0]["file"] == "media/salmon.png", read
  '';
}
