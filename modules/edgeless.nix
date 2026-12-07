# Edgeless: the box with no edge of any kind (losos.edgeless).
#
# The fallback for a mesh that has to work before the edge does
# (handbook/docs/in-depth/edgeless.md). Everything the box does on its own
# keeps working, and boxes still find and talk to each other on their own
# network: each publishes `<hostName>.local` and `_losos._tcp` over mDNS
# (modules/mdns.nix, modules/configuration.nix) and answers other boxes at
# `https://<name>.local/mesh/v1/link`, where each box has its own key and
# refuses a different key under a name it already knows. That link is
# LosOS Cloud's (losos.cloud.mesh.*): sharing files and folders across
# boxes and editing together live. It needs no edge, no tunnel and no
# cluster, so here it is on by default.
#
# What only an edge can serve is held off with mkForce, so neither the
# admin pages nor a hand-edited overrides.nix can turn it back on in a way
# that half-works: the tunnel and the announce (losos.proxy.enable), the
# mesh cluster whose server is the edge VPS (losos.cluster.enable, and
# Longhorn under losos.sharingMyStorage), the local gateway's secondary
# cluster (losos.sharingLocally), and the llama.cpp RPC server the edge
# reaches through the tunnel (losos.inference.lend.enable). lososd is told
# with LOSOS_EDGELESS: it then probes no registrar, browses for no edge,
# answers `edgeless: true` on GET /api/edge, and refuses those settings
# with a sentence saying why (backend/src/edge.rs).
#
# Unlocking never asks an edge either: the disk key may be sealed to the
# TPM2, to the TPM2 and a Tang server of the owner's own, or to the keyfile
# path, but not to an edge's Tang key (`losos-install --tang-edge`), which
# the assertion below refuses at evaluation time instead of at the first
# boot that cannot reach it.
{
  config,
  lib,
  ...
}:

let
  on = config.losos.edgeless;
  edgeTang = builtins.filter (t: t.edge or false) config.losos.tpm.tang;
in
{
  config = lib.mkIf on {
    losos.proxy.enable = lib.mkForce false;
    losos.cluster.enable = lib.mkForce false;
    losos.cluster.shareCompute = lib.mkForce false;
    losos.sharingMyStorage = lib.mkForce false;
    losos.sharingLocally = lib.mkForce false;
    losos.inference.lend.enable = lib.mkForce false;

    # On by default: the mesh without an edge is exactly this link. Still a
    # setting the owner may turn off on the Advanced pane.
    losos.cloud.mesh.enable = lib.mkDefault true;

    # The link and the box's own names both ride mDNS; an edgeless box with
    # it off could not be found at all.
    losos.mdns.enable = lib.mkForce true;

    systemd.services.lososd.environment.LOSOS_EDGELESS = "1";

    # The overlays are one switch each, and the box provisions everything
    # behind it: the daemon (modules/hidden-lib.nix), the published front
    # door (modules/hidden-services.nix) and the local proxy losos-cloud
    # dials through. The person never configures or reaches Tor or I2P.
    losos.hidden.tor.enable = lib.mkIf config.losos.edgelessOverlays.tor true;
    losos.hidden.i2p.enable = lib.mkIf config.losos.edgelessOverlays.i2p true;
    # nixpkgs' Tor module leaves the SOCKS port off (SOCKSPort 0) for a
    # hidden-service-only box; the `.onion` dialer needs it, on loopback.
    # `client.enable` is the module's supported switch for that.
    services.tor.client.enable = lib.mkIf config.losos.edgelessOverlays.tor true;
    # i2pd's HTTP CONNECT proxy, off on a hidden-service-only box: the
    # `.i2p` dialer needs it, and nothing outside loopback may use it.
    services.i2pd.settings.httpproxy.enabled = lib.mkIf config.losos.edgelessOverlays.i2p (lib.mkForce true);

    assertions = [
      {
        assertion = edgeTang == [ ];
        message =
          "losos.edgeless: the disk key is sealed to an edge's Tang server"
          + " (losos.tpm.tang entry with edge = true, from `losos-install --tang-edge`),"
          + " which an edgeless box would need at every boot. Reinstall with"
          + " the TPM2, a Tang server of your own (--tang), or the keyfile.";
      }
    ];
  };
}
