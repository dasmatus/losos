# The disko script the installer's clone evaluates to in ../installer-edge.nix,
# built here because that machine has no network to build it with. The box
# draws its own key on the edge during the install, and the script does not
# depend on that key.
{ self, edgeUrl }:
(self.nixosConfigurations.install.extendModules {
  modules = [
    {
      losos.targetDrives = [ "/dev/vdb" ];
      losos.tpm.tang = [
        {
          url = "${edgeUrl}/tang/00000000000000000000000000000000";
          thumbprint = "known-only-at-run-time-0000";
          edge = true;
        }
      ];
    }
  ];
}).config.system.build.destroyFormatMount
