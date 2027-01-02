# The two full installs of iso-install.nix: one clones the repository with Git,
# as the normal ISO does from GitHub, and one unpacks the medium's bundle.
{ pkgs, self }:
{
  losos-iso-install = import ./iso-install.nix { inherit pkgs self; };
  losos-iso-install-medium = import ./iso-install.nix {
    inherit pkgs self;
    carried = true;
  };
}
