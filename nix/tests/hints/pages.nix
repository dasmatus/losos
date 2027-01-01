# What nix/tests/hints.nix photographs: each page as it loads and, with
# `hovers`, once more with the mouse resting on the title whose explanation
# opens at the cursor.
{ pkgs, hovers }:

let
  id = name: "[data-testid=${name}]";
  heading = name: {
    role = "heading";
    inherit name;
  };
  store = id "store-item";
  greeting = id "overview-greeting";
  # The first title on the page that has an explanation.
  explained = "main :is(h1, h2, p, [data-slot=hint-trigger], [data-slot=item-title])[aria-describedby]:visible";

  web = [
    {
      name = "overview";
      path = "/";
      wait.selector = greeting;
    }
    {
      name = "store";
      path = "/apps?view=services";
      wait.selector = store;
      hover.selector = "${store} [aria-describedby]";
    }
    {
      name = "storage";
      path = "/storage";
      wait = heading "Storage";
    }
    {
      name = "search";
      path = "/";
      wait.selector = greeting;
      steps = [
        { press = "Control+k"; }
        { waitFor.role = "combobox"; }
        { type = "sto"; }
        { sleep = 1500; }
      ];
    }
    {
      name = "account";
      path = "/settings/account";
      wait = heading "Password";
      hover.selector = "h2 [data-slot=accordion-title]:text-is('Password')";
    }
    {
      name = "security";
      path = "/settings/security";
      wait = heading "Security";
      hover.selector = explained;
    }
    {
      name = "problems";
      path = "/settings/problems";
      wait = heading "Problems";
      hover.selector = explained;
    }
  ];

  basic = [
    {
      name = "basic-store";
      path = "/basic/apps?view=services";
      wait.selector = store;
    }
    {
      name = "basic-problems";
      path = "/basic/settings/problems";
      hover.selector = "main [data-basic-hint]:visible";
    }
  ];

  signIn = [
    {
      name = "sign-in";
      path = "/auth/";
      wait.selector = ".brand .name";
      hover.selector = ".brand .name";
    }
  ];

  shot = page: extra: {
    inherit (page) name path;
    settle = 800;
    steps =
      (if page ? wait then [ { waitFor = page.wait; } ] else [ ]) ++ (page.steps or [ ]) ++ extra;
  };
  hovered =
    page:
    shot page [
      { inherit (page) hover; }
      { sleep = 600; }
    ]
    // {
      name = "${page.name}-hint";
    };
  plan =
    script: list:
    pkgs.writeText "hints-plan.json" (
      builtins.toJSON {
        inherit script;
        width = 1280;
        height = 800;
        shots =
          map (page: shot page [ ]) list
          ++ (if hovers then map hovered (builtins.filter (page: page ? hover) list) else [ ]);
      }
    );
in
{
  web = plan true web;
  basic = plan false basic;
  signIn = plan true signIn;
}
