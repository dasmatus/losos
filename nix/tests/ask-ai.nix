# nixos-test-vms config for Ask AI answered by the box alone: the real
# lososd, assistant plugin, nginx, LosOS Login, LosOS Cloud and admin UI,
# over a stand-in for Ollama (assistant-model-stand-in.py), because a real
# model under TCG takes hours. It checks that
#
#   * the box serves no in-browser model any more (/ai-model/ is gone);
#   * with `ai.thinking` on, an ask reasons first, and the page says so;
#   * an answer that repeats a sentence is cut there and the page says so;
#   * reasoning that loops is stopped, and the box asks again without it,
#     so the person still gets an answer.
#
# The pictures (Settings > AI, and Ask AI in LosOS Office while it thinks
# and once it answers) are taken by the driver's own Chromium through a
# SOCKS proxy on the laptop. `repo` and `old` build the same box from
# another tree, for a pull request's "before" pictures.
{
  pkgs,
  repo ? null,
  old ? false,
}:

let
  inherit (pkgs) lib;
  from = path: if repo == null then ../.. + "/${path}" else "${repo}/${path}";
  lososPkgs = import (from "nix/packages.nix") { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  model = "qwen3.5:0.8b";
  answers = pkgs.writeText "answers.json" (
    builtins.toJSON [
      {
        when = "allotment";
        # Two minutes of reasoning under TCG, long enough to be pictured.
        pace = 2;
        thinking = "The person wants a short summary of the picked lines. They meet on Saturday at nine at the allotment and stay until lunch. Everyone brings gloves, a spade and water. Eva brings seedlings. Two sentences are enough. ";
        answer = "The group meets at the allotment on Saturday at nine and stays until lunch. Everyone brings gloves, a spade and water, and Eva brings the seedlings from her balcony. Everyone brings gloves, a spade and water, and Eva brings the seedlings from her balcony. Everyone brings gloves";
      }
      {
        when = "boathouse";
        thinking = "I should answer the question in one sentence. I should answer the question in one sentence. I should answer the question in one sentence. ";
        answer = "They meet at nine on Saturday at the boathouse.";
      }
    ]
  );
  standIn = pkgs.writeShellScript "assistant-model-stand-in" ''
    exec ${pkgs.python3}/bin/python3 ${./assistant-model-stand-in.py} 11434 ${model} ${answers}
  '';
in
pkgs.testers.nixosTest {
  name = if old then "losos-ask-ai-before" else "losos-ask-ai";
  globalTimeout = 3 * 3600;

  nodes = {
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
        admin.ui = import (from "nix/tests/admin-ui-without-lab.nix") lososPkgs.losos-admin-ui;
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
  };

  testScript = ''
    OLD = ${if old then "True" else "False"}
    CAPTURE = "${screens.capture}/bin/losos-capture"
  ''
  + builtins.readFile ./ask-ai.py;
}
