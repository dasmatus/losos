# nixos-test-vms config for the box's AI reading the box's own handbook
# (backend/handbook-core): the real lososd, assistant plugin, admin UI with
# Diagrams and built handbook, over a stand-in for Ollama. It checks that
#
#   * a question about the box reaches the model with the handbook's parts
#     and careful settings, and the answer names the pages it read;
#   * those pages open from the box, at the heading named;
#   * a question the handbook says nothing about gets no part of it;
#   * Ask AI over a whole diagram sends its groups and arrows.
#
# `repo` and `old` build the same box from another tree, for a pull
# request's "before" pictures. `ollama` is the host:port of a real Ollama
# the box can reach (10.0.2.2:11434 for one on the machine running the
# test), so the pictures show what the model really answers. What was sent is
# then not checked, because only the stand-in keeps it.
{
  pkgs,
  repo ? null,
  old ? false,
  ollama ? null,
}:

let
  inherit (pkgs) lib;
  from = path: if repo == null then ../.. + "/${path}" else "${repo}/${path}";
  screens = import ./screens { inherit pkgs; };
  handbook = (import (from "nix/packages.nix") { inherit pkgs; }).losos-handbook;
  answers = pkgs.writeText "answers.json" (
    builtins.toJSON [
      {
        when = "back up my box";
        answer = "Open Settings, then Backups, and enter the bucket's address and keys. The recovery code is the password of the backup.";
      }
      {
        when = "KV cache on Render";
        answer = "Both caches write to the KV cache on Render, which passes the paths on to the two databases on Neon.";
      }
    ]
  );
  nodes = import ./ask-ai-box.nix {
    inherit pkgs from answers;
    ui = lib.id;
  };
in
pkgs.testers.nixosTest {
  name = if old then "losos-ask-handbook-before" else "losos-ask-handbook";
  globalTimeout = 3 * 3600;

  nodes = nodes // {
    box = _: {
      imports = [ nodes.box ];
      losos.admin.handbook = handbook;
      # As a box comes: the model answers without reasoning first.
      losos.ai.thinking = lib.mkForce false;
      # What modules/builder.nix sets.
      systemd.services.lososd.environment = {
        LOSOS_ASSISTANT_THINKING = lib.mkForce "0";
      }
      // lib.optionalAttrs (!old) { LOSOS_HANDBOOK_PASSAGES = "${handbook}/passages"; };
      # lososd asks a model on loopback only, so a real one is forwarded there.
      systemd.services.assistant-model-stand-in = lib.mkIf (ollama != null) {
        serviceConfig.ExecStart = lib.mkForce "${pkgs.socat}/bin/socat TCP-LISTEN:11434,bind=127.0.0.1,fork,reuseaddr TCP:${ollama}";
      };
    };
  };

  testScript = ''
    OLD = ${if old then "True" else "False"}
    REAL = ${if ollama == null then "False" else "True"}
    CAPTURE = "${screens.capture}/bin/losos-capture"
    DIAGRAM = "${./ask-handbook/caches.json}"
  ''
  + builtins.readFile ./ask-handbook.py;
}
