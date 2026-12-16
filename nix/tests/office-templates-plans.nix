# The pictures nix/tests/office-templates.nix takes, as plans for
# nix/tests/screens/capture.ts: the store's Templates view on a light desktop
# and a dark phone, its company group, then three templates (a letter, a
# thesis and an invoice) added and opened in LosOS Office.
# Before the change (`after` false) the same screens are taken on the
# earlier UI: the store with no Templates view, and the three templates, put in
# the owner's files by the test, opened in that UI's Office.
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
  # Opens a group of the Templates view (each is an accordion; only
  # Letters starts open).
  fold = family: {
    click.selector = "[data-testid=store-templates-${family}] [data-slot=accordion-trigger]";
  };
  # Opens a file of the owner's in LosOS Office from its folder.
  open = folder: name: [
    { goto = "/cloud/files/Templates/${folder}"; }
    # Under TCG the first visit to LosOS Cloud is still settling when the
    # list appears, and Playwright never finds the link stable: let it rest.
    { waitFor.selector = "[data-entry=\"${name}\"] a[href]"; }
    { sleep = 5000; }
    { click.selector = "[data-entry=\"${name}\"] a[href]"; }
    { waitFor.selector = "[data-testid=paper-page]"; }
    { sleep = 1500; }
  ];
  din = "Letter, DIN 5008 Form B.tmplt";
  thesis = "Záverečná práca, STN ISO 7144.tmplt";
  invoice = "Rechnung.tmplt";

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
        {
          name = "store-companies";
          path = if after then "/apps?view=templates" else "/apps";
          waitFor.selector = if after then ready else "[data-testid=store-shelf]";
          steps = lib.optionals after [
            (fold "company")
            { sleep = 500; }
            { scroll.selector = "[data-testid=store-templates-company]"; }
          ];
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
      shots = [
        (
          if after then
            {
              name = "template-added";
              path = "/apps?view=templates";
              waitFor.selector = ready;
              steps =
                add "din-5008-form-b"
                ++ [ (fold "academic") ]
                ++ add "stn-iso-7144-thesis"
                ++ [ (fold "company") ]
                ++ add "de-rechnung";
            }
          else
            {
              name = "template-added";
              path = "/apps";
              waitFor.selector = "[data-testid=store-shelf]";
            }
        )
        {
          name = "din-5008-letter";
          path = "/cloud/files";
          steps = open "Germany" din ++ lib.optional after { waitFor.selector = ".letter-address"; };
        }
        {
          name = "stn-thesis";
          path = "/cloud/files";
          steps = open "Slovakia" thesis;
        }
        {
          name = "de-rechnung";
          path = "/cloud/files";
          steps = open "Germany" invoice;
        }
      ];
    };
  };
in
{
  inherit
    plans
    din
    thesis
    invoice
    ;
}
