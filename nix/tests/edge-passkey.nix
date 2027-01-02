# Signing in to an edge gateway through a box: the machines of edge-people.nix,
# with the calls that the gateway's page and the box's page make.
#
# 1. An administrator of the gateway links the account they have on the box,
#    which asks for a second step behind their session there: a password alone
#    is refused, and the spare key too.
# 2. From then on the box's approval opens the gateway's page, once.
# 3. Someone else's account on the same box does not, nor an approval that was
#    made up, and a box that left the gateway vouches for nobody.
#
# The second step is an authenticator app here; to LosOS Login a passkey is
# the same level (backend/tests/signon_passkeys.rs).
{
  pkgs,
  lososPkgs ? import ../packages.nix { inherit pkgs; },
}:

import ./edge-people.nix {
  inherit pkgs lososPkgs;
  name = "losos-edge-passkey";
  script = ./edge-passkey.py;
}
