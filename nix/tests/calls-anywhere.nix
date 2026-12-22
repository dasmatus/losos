# nixos-test-vms config for answering a call away from LosOS Chat
# (backend/src/calls/rings.rs, admin-ui/app/src/calls/incoming.tsx,
# admin-ui/app/src/chat/answer.tsx) and for what the notification centre
# keeps, on the box and with the browsers of nix/tests/calls.nix:
#
#   * Matus is in LosOS Cloud when Eva calls: the page rings, Answer opens
#     the call over it on frames only the two can read, and hanging up
#     leaves him where he was;
#   * with a chat tab open as well, that tab lets go of its Matrix client
#     for the call and is signed in again after it;
#   * on a settings page he declines, and Eva's call ends;
#   * a call nobody takes is a missed call under the bell, with icons to
#     call back and to write, and his own saved profile is not listed there;
#   * every action on a notification is an icon with no words.
#
# The pictures land in result/shots/pr/. `before` takes the same pictures on
# a tree without any of it.
{
  pkgs,
  before ? false,
}:

import ./calls.nix {
  inherit pkgs;
  scenario = {
    name = "losos-calls-anywhere";
    modules = [
      ../../modules/cloud.nix
      {
        losos.cloud = {
          enable = true;
          photos.faces = false;
        };
      }
    ];
    script = ''
      BEFORE = ${if before then "True" else "False"}
      ${builtins.readFile ./calls-anywhere.py}
    '';
  };
}
