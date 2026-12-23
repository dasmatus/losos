# nixos-test-vms config for the actions in the search
# (admin-ui/app/src/palette/), on the box, people and data of
# nix/tests/home.nix: from Storage a new event opens in Calendar and a new
# folder in LosOS Cloud, a page of its own, where it is made, and a new
# room in LosOS Chat, another one; Eva can be called by name; an open
# issue's priority is set from the same search.
#
# `beforeUi` is home.nix's: the admin pages from before this, for the pull
# request's "before" pictures of the same searches.
{
  pkgs,
  beforeUi ? null,
}:

let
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
  plan =
    variants: shots:
    pkgs.writeText "search-plan.json" (
      builtins.toJSON {
        width = 1280;
        height = 800;
        inherit variants shots;
      }
    );
  field.waitFor.selector = "dialog[open] [role=combobox]";
  # The search opened on `path`, with `words` typed, once `settled` is there.
  search =
    name: path: ready: words: after:
    {
      inherit name path;
      settle = 2500;
      waitFor.selector = ready;
      steps = [
        { press = "Control+k"; }
        field
      ]
      ++ (if words == "" then [ ] else [ { type = words; } ])
      ++ after;
    };
  option = name: { waitFor.selector = "[role=listbox] [role=option]:has-text('${name}')"; };
  dialog = name: { waitFor.selector = "dialog[open] h2:has-text('${name}')"; };
  storage = "main h1";
  issue = "/repos/issues/p/GAR?open=GAR-1";
  reader = "article h2, article textarea, article [data-prop=priority]";
in
import ./home.nix {
  inherit pkgs beforeUi;
  name = "losos-search-actions";
  script = ./search-actions.py;
  plans = {
    after = plan looks [
      (search "storage" "/storage" storage "" [ (option "Add a disk") ])
      (search "event" "/storage" storage "new event" [ (option "New event") ])
      (search "event-opened" "/storage" storage "new event" [
        (option "New event")
        { press = "Enter"; }
        (dialog "New event")
      ])
      (search "room" "/storage" storage "room" [ (option "New room") ])
      # Chat's sync keeps a connection busy, so this one never goes quiet.
      (
        search "room-opened" "/storage" storage "room" [
          (option "New room")
          { press = "Enter"; }
          (dialog "New room" // { timeout = 180000; })
        ]
        // {
          live = true;
        }
      )
      (search "call" "/storage" storage "call eva" [ (option "Video call Eva") ])
      (search "issue" issue reader "priority" [ (option "Set priority: Urgent") ])
    ];
    previous = plan looks [
      (search "storage" "/storage" storage "" [ ])
      (search "event" "/storage" storage "new event" [ ])
      (search "room" "/storage" storage "room" [ ])
      (search "call" "/storage" storage "call eva" [ ])
      (search "issue" issue reader "priority" [ ])
    ];
    act = plan [ (builtins.head looks) ] [
      (search "folder" "/storage" storage "new folder" [
        (option "New folder")
        { press = "Enter"; }
        (dialog "New folder")
        { type = "Harvest"; }
        { press = "Enter"; }
        { waitFor.selector = "[data-entry=Harvest]"; }
      ])
      (search "urgent" issue reader "priority urgent" [
        (option "Set priority: Urgent")
        { press = "Enter"; }
        { gone.selector = "dialog[open]"; }
        { sleep = 4000; }
      ])
    ];
  };
}
