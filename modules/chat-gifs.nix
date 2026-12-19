# GIFs in LosOS Chat: what lososd tells the chat page (GET /api/chat's
# `gifs`, backend/src/chat_gifs.rs) about GIPHY and Tenor. The options are
# in modules/options-chat-gifs.nix, the page's policy for them in
# modules/containers.nix (chatCsp). Imported by modules/chat.nix.
#
# Nothing here reaches GIPHY or Tenor from the box. GIPHY's API terms want
# the search and every picture fetched by the browser, never proxied or
# cached, so the page talks to GIPHY itself; Tenor's search API is closed,
# and only its per-GIF embed page can still be framed.
{
  config,
  lib,
  ...
}:
let
  cfg = config.losos.chat.gifs;
in
{
  config = lib.mkIf config.lososInternal.chat {
    assertions = [
      {
        assertion = !cfg.giphy.enable || cfg.giphy.key != "";
        message = "losos.chat.gifs.giphy.enable needs losos.chat.gifs.giphy.key: GIPHY answers no search without one.";
      }
    ];

    systemd.services.lososd.environment = {
      LOSOS_CHAT_GIPHY_KEY = lib.optionalString cfg.giphy.enable cfg.giphy.key;
      LOSOS_CHAT_GIPHY_RATING = cfg.giphy.rating;
      LOSOS_CHAT_TENOR = if cfg.tenor.enable then "1" else "0";
    };
  };
}
