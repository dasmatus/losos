# The credentials LosOS Login's secrets are kept in (modules/credentials.nix):
# the key that seals the authenticator app secrets LosOS Login keeps, and
# lososd's secret for asking LosOS Login about a terminal or companion token.
# Kept apart from modules/identity.nix, which imports this file.
{ config, lib, ... }:
let
  cfg = config.losos.identity;
  enabled = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  secretsDir = "/var/secrets/losos-identity";
  lososdSecret = "${secretsDir}/oidc-lososd";
in
{
  config = lib.mkIf enabled {
    losos.credentials.entries = lib.optionalAttrs cfg.rqlite.enable {
      # What rqlite asks of every program (login-rqlite.nix). Neither is
      # rotatable from the pane: a new value on one box of a cluster would
      # shut it out of the others.
      rqlite-password = {
        app = "login";
        description = "Opens the database LosOS Login keeps sessions and second factors in.";
        format = "hex-32";
        services = [
          "losos-login-rqlite"
          "losos-login"
          "losos-login-import"
          "lososd"
        ];
      };
      # An Ed25519 key. login-rqlite.sh makes the certificate from it.
      rqlite-tls-key = {
        app = "login";
        description = "This box's own key for encrypting that database's traffic.";
        format = "hex-32";
        services = [ "losos-login-rqlite" ];
      };
    } // {
      # Made again with its digest by losos-identity-setup in modules/identity.nix.
      oidc-lososd = {
        app = "login";
        description = "lososd's own secret for asking LosOS Login about a companion token.";
        format = "hex-64";
        services = [ "lososd" ];
        legacy = [ lososdSecret ];
      };
      # Not rotatable from the pane: a new key opens none of the app
      # secrets sealed with the old one.
      login-factor-key = {
        app = "login";
        description = "Seals the authenticator app secrets LosOS Login keeps.";
        format = "hex-64";
        services = [
          "losos-login"
          "losos-login-import"
        ];
      };
      # The key an older build's sign-in encrypted its database with, kept
      # only so modules/login-import.nix can read that database once.
      authelia-storage = {
        app = "login";
        description = "Opens what an older LosOS Login kept, for moving second factors over once.";
        format = "hex-64";
        services = [ "losos-login-import" ];
        legacy = [ "${secretsDir}/storage" ];
      };
    };
  };
}
