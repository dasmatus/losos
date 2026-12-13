# On-device AI (admin-ui/app/src/ai/on-device): the one small model every
# LosOS app's AI runs on in the browser, served at /ai-model/.
#
# Static files, LAN only, fixed versions hashed in nix/on-device-ai.nix;
# nothing is downloaded on a box. Only while the AI master switch is off
# (losos.ai.disable); no new options.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  model = import ../nix/on-device-ai.nix { inherit pkgs; };
  lanOnly = import ./lan-only.nix;
in
{
  config = lib.mkIf (!config.losos.ai.disable) {
    services.nginx.virtualHosts."losos-front".locations."/ai-model/" = {
      alias = "${model}/";
      extraConfig = lanOnly;
    };
  };
}
