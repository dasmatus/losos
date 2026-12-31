# The box with Ask AI and the laptop its browser goes through, shared by
# nix/tests/ask-ai.nix and nix/tests/ask-handbook.nix: the real lososd,
# assistant plugin, nginx, LosOS Login, LosOS Cloud and admin UI, over a
# stand-in for Ollama that says what `answers` tells it. `from` finds a file
# in the tree under test, and `ui` picks which admin UI the box serves.
{
  pkgs,
  from,
  answers,
  ui,
  old ? false,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import (from "nix/packages.nix") { inherit pkgs; };
  model = "qwen3.5:0.8b";
  standIn = pkgs.writeShellScript "assistant-model-stand-in" ''
    exec ${pkgs.python3}/bin/python3 ${./assistant-model-stand-in.py} 11434 ${model} ${answers}
  '';
in
{
  box = _: {
    imports =
      map (m: from "modules/${m}.nix") [
        "options"
        "containers"
        "tls"
        "daemon"
        "identity"
        "cloud"
        "config-repo"
      ]
      ++ lib.optional old (from "modules/on-device-ai.nix");
    networking.hostName = "mattbox";
    losos = {
      hostName = "mattbox";
      backend.package = lososPkgs.losos-ctl;
      backend.plugins = lososPkgs.losos-plugins;
      admin.ui = ui lososPkgs.losos-admin-ui;
      cloud.enable = true;
      git.enable = false;
      # The master switch off, as on a box whose owner uses Ask AI.
      ai.disable = false;
    }
    # Reasoning is off by default; on here, so the page shows it.
    // lib.optionalAttrs (!old) { ai.thinking = true; };
    systemd.services.lososd.environment = {
      # What modules/builder.nix sets, pointed at the stand-in.
      LOSOS_ASSISTANT_URL = "http://127.0.0.1:11434";
      LOSOS_ASSISTANT_MODEL = model;
      LOSOS_ASSISTANT_CONTEXT = "8192";
      LOSOS_ASSISTANT_THINKING = "1";
    };
    systemd.services.assistant-model-stand-in = {
      wantedBy = [ "multi-user.target" ];
      before = [ "lososd.service" ];
      serviceConfig = {
        ExecStart = standIn;
        DynamicUser = true;
        StateDirectory = "assistant-stand-in";
      };
    };
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
      group = "notshared";
      homeMode = "700";
    };
    users.groups.notshared.gid = 1000;
    systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
    ];
    virtualisation = {
      memorySize = 3072;
      cores = 2;
      diskSize = 4096;
      vlans = [ 1 ];
    };
  };

  laptop =
    { nodes, ... }:
    {
      networking.extraHosts = "${nodes.box.networking.primaryIPAddress} mattbox.local";
      systemd.services.socks = {
        wantedBy = [ "multi-user.target" ];
        after = [ "network-online.target" ];
        wants = [ "network-online.target" ];
        serviceConfig = {
          ExecStart = "${pkgs.microsocks}/bin/microsocks -i 0.0.0.0 -p 1080";
          DynamicUser = true;
        };
      };
      networking.firewall.allowedTCPPorts = [ 1080 ];
      virtualisation.forwardPorts = [
        {
          from = "host";
          host.port = 1080;
          guest.port = 1080;
        }
      ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      virtualisation.vlans = [ 1 ];
    };
}
