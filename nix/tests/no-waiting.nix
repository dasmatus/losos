# nixos-test-vms config for moving between pages without a loading screen
# (admin-ui/app/src/kept/), on the box, people and data of
# nix/tests/home.nix. A browser signed in as Matus walks the sidebar twice,
# every answer of the box a third of a second late, and looks at each frame
# for a spinner, a placeholder or an empty page (no-waiting-walk.ts). Every
# page is photographed as it is a moment after the click.
#
# `beforeUi` is home.nix's: the admin pages from before this, for the pull
# request's "before" pictures of the same walk.
{
  pkgs,
  beforeUi ? null,
}:

let
  driver = pkgs.playwright-driver;
  walk = pkgs.writeShellScript "losos-walk" ''
    export PLAYWRIGHT_BROWSERS_PATH=${driver.browsers-chromium}
    export FONTCONFIG_FILE=${import ./fonts.nix { inherit pkgs; }}
    export PLAYWRIGHT_CORE=${driver}/index.mjs
    exec ${pkgs.bun}/bin/bun ${./no-waiting-walk.ts} "$@"
  '';
in
import ./home.nix {
  inherit pkgs beforeUi;
  name = "losos-no-waiting";
  script = ./no-waiting.py;
  plans = { inherit walk; };
}
