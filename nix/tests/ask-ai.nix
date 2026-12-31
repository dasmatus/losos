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
  from = path: if repo == null then ../.. + "/${path}" else "${repo}/${path}";
  screens = import ./screens { inherit pkgs; };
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
in
pkgs.testers.nixosTest {
  name = if old then "losos-ask-ai-before" else "losos-ask-ai";
  globalTimeout = 3 * 3600;

  nodes = import ./ask-ai-box.nix {
    inherit
      pkgs
      from
      answers
      old
      ;
    ui = import (from "nix/tests/admin-ui-without-lab.nix");
  };

  testScript = ''
    OLD = ${if old then "True" else "False"}
    CAPTURE = "${screens.capture}/bin/losos-capture"
  ''
  + builtins.readFile ./ask-ai.py;
}
