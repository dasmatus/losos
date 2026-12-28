# The first run without JavaScript, /basic/setup (the script page is
# /setup; both are drawn from admin-ui/app/src/screens/wizard/, this one by
# backend/plugins/basic/src/setup/).
#
# Two things set it apart from the other pages under /basic/:
#
#   * It answers on plain http as well. Its first step is the certificate
#     that makes https possible, and an owner may stay without one.
#   * Whoever set the box up over http goes on there with the spare key, as
#     the script page does, because LosOS Login's cookie is https only. So
#     /basic/ on http is open to a browser that holds a key, and sends every
#     other one to setup, which sends it on to https once the box has an
#     owner.
{ config, lib, ... }:

let
  admin = config.losos.admin;
  entry = if config.losos.identity.enable then "$losos_basic_entry" else "/basic/sign-in";
  enabled = admin.enable && admin.ui != null;
in
{
  config = lib.mkIf enabled {
    # A browser on plain http without a spare key (modules/identity.nix
    # defines $losos_proto).
    services.nginx.appendHttpConfig = lib.mkIf config.losos.identity.enable ''
      map "$losos_proto|$cookie_losos_spare" $losos_basic_keyless {
          default 0;
          "~*^http\|(?![0-9a-f]+$)" 1;
      }
      map $losos_basic_keyless $losos_basic_entry {
          default /basic/sign-in;
          1 /basic/setup;
      }
    '';
    services.nginx.virtualHosts."losos-front".locations = {
      "= /basic/setup" = {
        proxyPass = "http://127.0.0.1:${toString admin.apiPort}/api/basic/setup";
        extraConfig = ''
          ${import ./lan-only.nix}
          ${import ./basic-to-lososd.nix}
          # Nobody is signed in here: the plugin asks lososd as nobody, or
          # with the spare key the claim handed this browser.
          proxy_set_header Authorization "";
          proxy_set_header Remote-User "";
          proxy_set_header Remote-Groups "";
          proxy_set_header X-Losos-As "";
          proxy_set_header X-Losos-Login-Session $cookie_losos_session;
          proxy_set_header X-Losos-Basic-Spare $cookie_losos_spare;
          # Setting the first password makes the owner's account.
          proxy_read_timeout 600s;
          proxy_send_timeout 600s;
        '';
      };
      # The plugin takes what the page's cookies and address were from
      # headers only /basic/ sets, so nobody may ask it past /basic/: with a
      # header of its own, a page on somebody else's name could take the box.
      "/api/basic/".return = "404";
      # Whom /basic/ turned away: to setup without a key on plain http (the
      # question modules/identity.nix asks answers 401 there), else to sign in.
      "@losos-basic-sign-in".extraConfig = "return 303 ${entry}?next=$losos_basic_back;";
    };
  };
}
