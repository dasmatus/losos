# The OCI image LosOS builds for an edge: restic's REST server.
#
# Boxes run no image of ours: LosOS Cloud (modules/cloud.nix) and LosOS Repos
# (modules/repos.nix) are plain services. The name is under `losos.local/`
# because a pull fails on a name that cannot resolve instead of quietly
# reaching Docker Hub.
#
# An edge does not build it. It comes from this project's own Nix binary
# cache, and a cache that is unreachable means the rebuild fails and the
# previous generation keeps running.
{ pkgs }:
{
  # restic's REST server, which an edge runs on a buyer's bought volume
  # (edge/registrar/src/server/storage.rs) so the buyer's box can keep its
  # restic backups there. The tag is the server's version
  # rather than the output hash, because the registrar is told the name by
  # modules/edge.nix and a box on another build may ask: the version is the
  # contract, and two builds of one version serve the same protocol.
  losos-image-rest-server = pkgs.dockerTools.buildLayeredImage {
    name = "losos.local/rest-server";
    tag = pkgs.restic-rest-server.version;
    compressor = "zstd";
    contents = [ pkgs.restic-rest-server ];
    config = {
      Entrypoint = [ "/bin/rest-server" ];
      User = "65534:65534";
    };
  };
}
