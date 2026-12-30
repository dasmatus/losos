# The edge's sign-in address (losos.edgeGateway.signIn): a page that asks for
# a name and opens the box that account is on. The registrar answers it
# (edge/registrar/src/server/sign_in.rs) under `/sign-in`, on the address it
# already has. Imported by modules/edge.nix, which hands
# `lososInternal.registrarArgs` to `serve`.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.edgeGateway;
  hosts = cfg.landing.hosts;
  # The page on the edge's own names too, ahead of the redirect to the
  # handbook there. The service and its limits are register.yml's
  # (modules/edge.nix).
  router = (pkgs.formats.yaml { }).generate "losos-edge-sign-in.yml" {
    http.routers.edge-sign-in = {
      rule = "(${lib.concatMapStringsSep " || " (host: "Host(`${host}`)") hosts}) && PathPrefix(`/sign-in`)";
      service = "register";
      middlewares = [
        "register-per-client"
        "register-buffer"
      ];
      entryPoints = [ "websecure" ];
      tls = {
        certResolver = "le";
        domains = map (host: { main = host; }) hosts;
      };
    };
  };
in
{
  options.losos.edgeGateway.signIn = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        One address for all the boxes behind this edge, `<edge>/sign-in`: a
        person types their name and is taken to a box that has their account,
        the same one each time unless it is busy. The LosOS app then shows
        this edge in place of its boxes. The box asks for the password on its
        own page, so none reaches the edge. Each box names its accounts to
        the edge as keyed hashes. The boxes should belong to one household or
        company: any of them can say it has an account, and whoever types that
        name may be taken to it.
      '';
    };
    boxes = lib.mkOption {
      type = lib.types.nullOr (lib.types.nonEmptyListOf (lib.types.strMatching "[^,[:space:]]+"));
      default = null;
      example = [ "den" ];
      description = ''
        The ids of the boxes people can be taken to, on an edge that also
        serves boxes of others; null takes every box of this edge.
      '';
    };
  };

  config = lib.mkIf cfg.enable {
    lososInternal.registrarArgs = lib.optionals cfg.signIn.enable [
      "--sign-in-boxes"
      (if cfg.signIn.boxes == null then "all" else lib.concatStringsSep "," cfg.signIn.boxes)
    ];
    systemd.tmpfiles.rules = [
      (
        if cfg.signIn.enable && hosts != [ ] then
          "L+ /etc/traefik/dynamic/edge-sign-in.yml - - - - ${router}"
        else
          "r /etc/traefik/dynamic/edge-sign-in.yml - - - - -"
      )
    ];
  };
}
