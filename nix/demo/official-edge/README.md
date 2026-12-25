# The official edge of the demos

`https://losos-edge.onrender.com` is a `losos-registrar` on Render's free plan,
kept for demos. It is the control plane only: no tunnel, no mesh, no market and
no gateway passport, so a box finds it and may turn sharing on, but is not
published through it and does not count it as official for the market. It stops
after 15 minutes without requests and needs up to a minute to start again.

The published installer and box name no edge. Two things do:

- `nixosConfigurations.iso-demo`, the installer medium for demos. Boxes it
  installs have the address in `modules/install-target.nix` as a default for
  `losos.edgeGateway.registrarUrl`:

      nix build .#nixosConfigurations.iso-demo.config.system.build.isoImage

- The one-line demos, [box-edge-box](../box-edge-box/README.md) and
  [edgeless](../edgeless/README.md). They pass the address to each box VM as
  the systemd credential `losos.edge-url`, which
  [`modules/edge-from-host.nix`](../../../modules/edge-from-host.nix) reads at
  boot. `--edge URL` or `LOSOS_DEMO_EDGE` names another edge, and `--edge none`
  names none. Images up to v0.8.0 ignore the credential.

An edge on the boxes' own network always comes first. The address is in
[`url.nix`](url.nix), and `checks.x86_64-linux.losos-demo-edge-eval` fails when
a script has a different address. `checks.x86_64-linux.losos-demo-edge` boots
boxes with the credential, without it and with a wrong one.
