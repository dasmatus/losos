# LosOS Tag's assistants as ordinary members of a Matrix group room, on a
# booted box (backend/src/http/tag_listen.rs, admin-ui/app/src/chat/).
#
# The box runs LosOS Login, lososd, nginx and Synapse as they ship, over a
# stand-in for Ollama (chat-bots/model.py): the VM cannot pull a model. It
# checks:
#
#   * an assistant invited to a group room joins it by itself;
#   * a message that names it in `m.mentions` (what every Matrix app sends),
#     by handle, or by a reply is answered there, and no other message is;
#   * the ask carries the question, the assistant's own instructions and
#     what the room said before it, the other assistant's answers included;
#   * an answer that names another member hands the turn to it, and one that
#     names an assistant outside the room does not;
#   * an invitation to an encrypted room is declined, with the reason;
#   * an edit asks nothing again, and neither does lososd starting anew;
#   * with the master AI switch off no assistant joins or answers.
#
# Before that, chat-bots/first_start.py leaves Synapse the database a killed
# first start leaves, and checks that chat comes up (modules/chat-first-start.nix).
#
#   nix build .#checks.x86_64-linux.losos-chat-bots   # result/shots/
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  ui = import ./ui-without-lab.nix { inherit pkgs lososPkgs; };
  model = "qwen3.5:0.8b";
in
pkgs.testers.nixosTest {
  name = "losos-chat-bots";
  globalTimeout = 2 * 3600;

  nodes = {
    # Carries the browser's traffic, which runs in the test driver.
    laptop = {
      networking.hosts."192.168.1.1" = [ "mattbox.local" ];
      networking.firewall.enable = false;
      systemd.services.socks = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig.ExecStart = "${pkgs.microsocks}/bin/microsocks -i 0.0.0.0 -p 1080";
      };
      virtualisation = {
        vlans = [ 1 ];
        forwardPorts = [
          {
            from = "host";
            host.port = 1080;
            guest.port = 1080;
          }
        ];
      };
    };
    box =
      { lib, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/containers.nix
          ../../modules/tls.nix
          ../../modules/daemon.nix
          ../../modules/identity.nix
          ../../modules/credentials.nix
          ../../modules/chat.nix
          ../../modules/ai.nix
        ];
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          git.enable = false;
          tpm.enable = false;
          # AI is off on a box until its owner turns it on.
          ai.disable = false;
        };
        # What modules/tag.nix sets, pointed at the stand-in.
        systemd.services.lososd.environment = {
          LOSOS_TAG = "1";
          LOSOS_AI_TAG = lib.mkForce "1";
          LOSOS_TAG_MODEL = model;
          LOSOS_TAG_URL = "http://127.0.0.1:11434";
        };
        # The same box with the master AI switch off.
        specialisation.aiOff.configuration.losos.ai.disable = lib.mkForce true;
        systemd.services.tag-model = {
          wantedBy = [ "multi-user.target" ];
          before = [ "lososd.service" ];
          serviceConfig = {
            ExecStart = "${pkgs.python3}/bin/python3 ${./chat-bots/model.py} 11434 ${model}";
            DynamicUser = true;
            StateDirectory = "tag-model";
          };
        };
        networking.hostName = "mattbox";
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
          pkgs.sqlite
        ];
        virtualisation = {
          memorySize = 3072;
          cores = 2;
          vlans = [ 1 ];
        };
      };
  };

  testScript = ''
    CAPTURE = "${screens.capture}/bin/losos-capture"
  ''
  + builtins.readFile ./chat-bots/matrix.py
  + builtins.readFile ./chat-bots/first_start.py
  + builtins.readFile ./chat-bots/script.py;
}
