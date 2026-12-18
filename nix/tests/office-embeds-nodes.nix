# The two machines of nix/tests/office-embeds.nix: the box with LosOS
# Cloud, LosOS Repos and LosOS Login behind the front vhost, and a laptop
# with Chromium. With `beforeUi`, the box's specialisation `before` serves
# that admin UI instead.
{
  pkgs,
  lososPkgs,
  noLab,
  beforeUi,
  shots,
}:

let
  inherit (pkgs) lib;
in
{
  box = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/mdns.nix
      ../../modules/containers.nix
      ../../modules/tls.nix
      ../../modules/daemon.nix
      ../../modules/identity.nix
      ../../modules/cloud.nix
      ../../modules/repos.nix
    ];
    networking.hostName = "mattbox";
    losos = {
      hostName = "mattbox";
      backend.package = lososPkgs.losos-ctl;
      admin.ui = noLab lososPkgs.losos-admin-ui;
      cloud.enable = true;
      git.enable = true;
      mdns.enable = true;
    };
    specialisation = lib.mkIf (beforeUi != null) {
      before.configuration.losos.admin.ui = lib.mkForce (noLab beforeUi);
    };
    environment.systemPackages = [
      pkgs.jq
      pkgs.curl
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      diskSize = 4096;
      vlans = [ 1 ];
    };
  };

  laptop = _: {
    services.avahi = {
      enable = true;
      nssmdns4 = true;
    };
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
      shots
    ];
    fonts.packages = [ pkgs.dejavu_fonts ];
    virtualisation = {
      memorySize = 3072;
      cores = 2;
      diskSize = 3072;
      vlans = [ 1 ];
    };
  };
}
