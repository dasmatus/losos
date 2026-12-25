# The OCI image LosOS builds for the mesh's storage: restic's REST server.
#
# Boxes run no image of ours for themselves: LosOS Cloud (modules/cloud.nix)
# and LosOS Repos (modules/repos.nix) are plain services. The name is under
# `losos.local/` because a pull fails on a name that cannot resolve instead
# of quietly reaching Docker Hub.
{ pkgs }:
{
  # restic's REST server, which runs beside a storage order's volume on the
  # box that sold it (modules/docker/storage.nix), so the buyer's box can
  # keep its restic backups there. The tag is the contract between the edge
  # and the box, not a version: two boxes on two builds serve the same
  # protocol, and the edge asks both for `:1`
  # (edge/registrar/src/storage/service.rs).
  losos-image-rest-server = pkgs.dockerTools.buildLayeredImage {
    name = "losos.local/rest-server";
    tag = "1";
    compressor = "zstd";
    contents = [ pkgs.restic-rest-server ];
    # Docker gives an empty volume the owner of the image's folder under it,
    # so this is what lets the server write to a new one.
    fakeRootCommands = "install -d -m 0700 -o 65534 -g 65534 data";
    config = {
      Entrypoint = [ "/bin/rest-server" ];
      User = "65534:65534";
    };
  };
}
