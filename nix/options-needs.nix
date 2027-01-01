# What one option of the document (nix/options-doc.nix) asks of another.
# nix/tests/options-needs.nix holds both lists to the option tree.
{
  # An option that takes effect only while another is on, or is not empty.
  # The settings pages grey the row and say why; the value still saves, so
  # the module has to cope with it.
  needs = {
    "vms.host" = "sharingMyStorage";
    "t3code.enable" = "vms.host";
    "inference.lend.enable" = "edgeGateway.tunnel.enable";
    # The Order button buys from the official edge's catalogue.
    "lab.ordering.enable" = "edgeGateway.tunnel.enable";
    # Super duper secure messaging mode rides on LosOS Chat.
    "superDuperSecureMessaging.enable" = "chat.enable";
    # GIPHY answers no search without a key (modules/options-chat-gifs.nix).
    "chat.gifs.giphy.enable" = "chat.gifs.giphy.key";
  };

  # An option the system does not build with unless another is on, or is not
  # empty: an assertion in a module says the same. lososd refuses an Apply
  # that breaks one (backend/state-core/src/options/requires.rs), because a
  # box whose settings do not build takes no nightly update either.
  requires = {
    "store.enable" = "docker.enable";
    "cluster.enable" = "docker.enable";
    "autoprovision.enable" = "hivemind.enable";
    "cache.substituters" = "cache.trustedPublicKeys";
    "identity.rqlite.join" = "identity.rqlite.advertiseAddr";
    "identity.rqlite.advertiseAddr" = "identity.rqlite.peerCertificates";
    "shared.fscrypt.enable" = "shared.fscrypt.keyFile";
    "kindashared.fscrypt.enable" = "kindashared.fscrypt.keyFile";
  };
}
