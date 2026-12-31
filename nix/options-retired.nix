# Retired options below the top level, which nix/options-doc.nix leaves out
# of the Advanced pane's document: each name, and why it is gone. Every one
# is still accepted from an older overrides.nix (modules/options.nix).
{
  "proxy.bootstrapTokenFile" =
    "retired with rathole; accepted from an older overrides.nix and ignored";
  "proxy.noisePublicKeyFile" =
    "retired with rathole; the edge's certificate is pinned in proxy.tunnelPinFile";
  "proxy.rathole" = "retired with rathole; accepted and ignored";
  "cache.ghcr.ephemeral" = "retired: the GHCR cache stores nothing; accepted and ignored";
  "tag.t3Bin" = "retired: assistants run on the box's own model; accepted and ignored";
  "tag.lososdBin" = "retired: assistants run on the box's own model; accepted and ignored";
  "tag.opencodeBin" = "retired: assistants run on the box's own model; accepted and ignored";
  "hardening.apparmor" = "retired: AppArmor is always on; accepted and ignored";
  "lab.libvirt" = "retired with Diagrams' device view; accepted and ignored";
  "apps.quadlets" = "retired: every app runs as a Swarm stack; accepted and ignored";
  "tag.spilloverStart" = "retired: nothing read it; accepted and ignored";
  "tag.spilloverPressured" = "retired: nothing read it; accepted and ignored";
  "cluster.kubeletPort" = "retired with Kubernetes; accepted and ignored";
  "cluster.k3s" = "retired with Kubernetes; accepted and ignored";
  "cluster.rke2" = "retired with Kubernetes; accepted and ignored";
  "ai.skypilot" = "retired with Kubernetes; accepted and ignored";
  "edge.skypilot" = "retired with Kubernetes; accepted and ignored";
  "edge.gateway.skypilot" = "retired with Kubernetes; accepted and ignored";
  "edgeGateway.skypilot" = "retired with Kubernetes; accepted and ignored";
  "edgeGateway.appliance.skypilot" = "retired with Kubernetes; accepted and ignored";
  "t3code.machines" = "retired: a box runs one T3 Code machine, for the edge; accepted and ignored";
  "autoprovision.mirror" =
    "retired: new PCs get their settings from the edge that boots them; accepted and ignored";
  "identity.rqlite.enable" = "retired: LosOS Login always keeps its data in rqlite";
  "identity.engine" = "retired: LosOS Login is the only sign-in";
}
