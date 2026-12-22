# The demo's edge, in one place: a losos-registrar on Render's free plan. It
# is the control plane only, with no tunnel, no mesh and no market, and it
# sleeps when nobody asks, so a box's first look at it can time out. The two
# bootstrap.ts scripts are fetched alone and carry their own copy, which
# ./eval.nix holds to this one.
"https://losos-edge.onrender.com"
