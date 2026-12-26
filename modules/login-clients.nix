# The OAuth clients LosOS Login knows (backend/src/signon/oauth/clients.rs),
# as the JSON file `losos-login --oauth-clients` reads at start.
# Imported by modules/login.nix.
#
# Three public clients sign in with the device code flow: the LosOS
# companion in people's AI tools (backend/src/companion.rs), the terminal
# (`losos login`) and LosOS Desktop's backups. The client ids are
# losos_access's COMPANION_CLIENT_ID, TUI_CLIENT_ID and BACKUPS_CLIENT_ID.
# The fourth, lososd, only asks about their tokens (introspection); its
# secret's digest is a file losos-identity-setup makes (modules/identity.nix)
# and systemd hands to the unit as a credential, at `digestFile`.
{ pkgs, digestFile }:
let
  hour = 60 * 60;
  deviceCode = "urn:ietf:params:oauth:grant-type:device_code";
  refreshing = {
    grants = [
      deviceCode
      "refresh_token"
    ];
    scopes = [
      "openid"
      "profile"
      "offline_access"
    ];
    # An hour, then a refresh token of 30 days.
    access_seconds = hour;
    refresh_seconds = 30 * 24 * hour;
  };
in
pkgs.writeText "losos-login-clients.json" (
  builtins.toJSON {
    clients = [
      (refreshing // {
        id = "losos-companion";
        name = "LosOS companion";
        grants = refreshing.grants ++ [ "urn:ietf:params:oauth:grant-type:token-exchange" ];
      })
      # lososd treats a terminal token as the person, so their role applies
      # (backend/src/http/devices/login.rs). The LosOS app trades it for a session of its
      # window (web_session, backend/src/signon/oauth/handoff.rs), and `losos
      # agents install` for the companion's tokens (vouches_for, exchange.rs).
      (refreshing // {
        id = "losos-tui";
        name = "LosOS terminal";
        web_session = true;
        vouches_for = [ "losos-companion" ];
      })
      {
        # One call that makes the person's own LosOS Cloud and LosOS Repos
        # credentials (POST /api/devices/backups): ten minutes, no refresh.
        id = "losos-backups";
        name = "LosOS Desktop backups";
        grants = [ deviceCode ];
        scopes = [
          "openid"
          "profile"
        ];
        access_seconds = 10 * 60;
      }
      {
        id = "lososd";
        name = "lososd";
        introspect = true;
        secret_digest_file = digestFile;
      }
    ];
  }
)
