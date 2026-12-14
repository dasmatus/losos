# The pictures nix/tests/office-templates.nix takes, as plans for
# nix/tests/screens/capture.ts: the store's Templates view on a light desktop
# and a dark phone, then two templates added and opened in LosOS Office.
# Before the change (`after` false) only the store's page is taken.
{ pkgs, after }:

let
  inherit (pkgs) lib;
  row = slug: "[data-item-id='template:losos:${slug}']";
  # The row's button is live once the rest of the shelf has loaded.
  ready = "${row "din-5008-form-b"} [data-testid=store-template-install]:not([disabled])";
  # Adds a template from its row and waits for the row to say so.
  add = slug: [
    { click.selector = "${row slug} [data-testid=store-template-install]"; }
    { waitFor.selector = "${row slug}[data-installed=true]"; }
  ];
  # Opens a file of the owner's in LosOS Office from its folder.
  open = folder: name: [
    { goto = "/cloud/files/Templates/${folder}"; }
    { click.selector = "[data-entry=\"${name}\"] a[href]"; }
    { waitFor.selector = "[data-testid=paper-page]"; }
    { sleep = 1500; }
  ];
  din = "Business letter, DIN 5008 Form B.tmplt";
  thesis = "Záverečná práca, STN ISO 7144.tmplt";

  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1280;
          height = 900;
        }
        // attrs
      )
    );

  plans = {
    store = plan "store" {
      variants = [
        {
          suffix = "light-desktop";
          colorScheme = "light";
          dpr = 2;
        }
        {
          suffix = "dark-phone";
          colorScheme = "dark";
          width = 390;
          height = 844;
          dpr = 2;
        }
      ];
      shots = [
        {
          name = "store-templates";
          path = if after then "/apps?view=templates" else "/apps";
          waitFor.selector = if after then ready else "[data-testid=store-shelf]";
        }
      ];
    };
    office = plan "office" {
      variants = [
        {
          suffix = "desktop";
          dpr = 2;
        }
      ];
      shots = lib.optionals after [
        {
          name = "template-added";
          path = "/apps?view=templates";
          waitFor.selector = ready;
          steps = add "din-5008-form-b" ++ add "stn-iso-7144-thesis";
        }
        {
          name = "din-5008-letter";
          path = "/cloud/files";
          steps = open "Germany" din ++ [ { waitFor.selector = ".letter-address"; } ];
        }
        {
          name = "stn-thesis";
          path = "/cloud/files";
          steps = open "Slovakia" thesis;
        }
      ];
    };
  };
in
{
  inherit plans din thesis;
}
