# GIFs in LosOS Chat (modules/chat-gifs.nix): GIPHY search in the composer
# and Tenor links shown as Tenor's own embed. Both are off by default,
# because both send whoever looks at a GIF to a company outside the box.
# Imported by modules/options-split.nix.
{
  config,
  lib,
  ...
}:
let
  cfg = config.losos.chat.gifs;
  # As lososd reads the key (backend/chat-core/src/chat_gifs.rs): without a
  # usable one GIPHY stays off, and the page's policy stays closed to it.
  giphy = cfg.giphy.enable && builtins.match "[A-Za-z0-9]+" (lib.trim cfg.giphy.key) != null;
in
{
  options.losos.chat.gifs = {
    giphy.enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Let people search GIPHY from LosOS Chat's composer and send the
        GIF they pick. GIPHY's terms want the search and every picture
        loaded from the browser itself, never through the box, so turning
        this on lets everyone's browser talk to GIPHY: GIPHY sees what
        people search for and which GIFs they look at. Stays off until
        losos.chat.gifs.giphy.key holds a key. Never in Super duper secure messaging
        mode.
      '';
    };

    giphy.key = lib.mkOption {
      type = lib.types.str;
      default = "";
      description = ''
        The API key from GIPHY's developer dashboard. It is handed to
        every chat page, because GIPHY wants the browser to make the
        search, so treat it as public. A new key is a beta key, limited
        by GIPHY to 100 searches an hour for the whole box.
      '';
    };

    giphy.rating = lib.mkOption {
      type = lib.types.enum [
        "g"
        "pg"
        "pg-13"
        "r"
      ];
      default = "g";
      description = ''
        The strongest GIPHY rating a search shows: g, pg, pg-13 or r.
      '';
    };

    tenor.enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Show a Tenor link sent in LosOS Chat as the GIF itself, in Tenor's
        own embed. Tenor's search API is closed, so the picker's Tenor tab
        opens Tenor's site for a link to paste. Each embed is Tenor's page,
        which loads Google's and Facebook's trackers for everyone who sees
        it. Shown in Chromium-based browsers only; others get the link.
      '';
    };
  };

  # What the chat page's Content-Security-Policy adds for them
  # (modules/containers.nix, chatCsp): GIPHY's API and pictures, Tenor's
  # embed frames. Empty strings while both are off.
  options.lososInternal.chatGifs = lib.mkOption {
    type = lib.types.attrsOf lib.types.str;
    internal = true;
    readOnly = true;
    default = {
      img = lib.optionalString giphy " https://*.giphy.com";
      connect = lib.optionalString giphy " https://api.giphy.com";
      frame = lib.optionalString cfg.tenor.enable "; frame-src https://tenor.com";
    };
  };
}
