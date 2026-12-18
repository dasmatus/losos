# The credentials LosOS Login's secrets are kept in (modules/credentials.nix):
# Authelia's own while it is the engine (losos.identity.engine), and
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
    losos.credentials.entries = {
      # Made again with its digest by losos-identity-setup in modules/identity.nix.
      oidc-lososd = {
        app = "login";
        description = "lososd's own secret for asking LosOS Login about a companion token.";
        format = "hex-64";
        services = [ "lososd" ];
        legacy = [ lososdSecret ];
      };
    }
    // lib.optionalAttrs (cfg.engine == "authelia") {
      authelia-jwt = {
        app = "login";
        description = "Signs the links LosOS Login sends to confirm who someone is.";
        format = "hex-64";
        services = [ "authelia-losos" ];
        rotate = true;
        legacy = [ "${secretsDir}/jwt" ];
      };
      authelia-session = {
        app = "login";
        description = "Protects the sessions of LosOS Login. A new one signs everyone out.";
        format = "hex-64";
        services = [ "authelia-losos" ];
        rotate = true;
        legacy = [ "${secretsDir}/session" ];
      };
      # Not rotatable from the pane: Authelia encrypts its database with it,
      # and a new key without `authelia storage encryption change-key` is a
      # database it can no longer open.
      authelia-storage = {
        app = "login";
        description = "Encrypts what LosOS Login stores: second factors and passkeys.";
        format = "hex-64";
        services = [ "authelia-losos" ];
        legacy = [ "${secretsDir}/storage" ];
      };
      # Signs the companion's tokens; a new one would sign every companion
      # out, so the pane leaves both alone.
      authelia-oidc-hmac = {
        app = "login";
        description = "Signs the tokens LosOS Login gives the AI agent companion.";
        format = "hex-64";
        services = [ "authelia-losos" ];
        legacy = [ "${secretsDir}/oidc-hmac" ];
      };
      authelia-oidc-jwks = {
        app = "login";
        description = "The private key LosOS Login signs its identity tokens with.";
        format = "rsa-2048";
        services = [ "authelia-losos" ];
        legacy = [ "${secretsDir}/oidc-jwks.pem" ];
      };
    };
  };
}
