# losos.identity.engine: which program signs people in behind /auth/.
# Imported by modules/options-split.nix; read by modules/identity.nix and
# modules/login.nix.
{ lib, ... }:
{
  options.losos.identity.engine = lib.mkOption {
    type = lib.types.enum [
      "authelia"
      "losos-login"
    ];
    default = "authelia";
    description = ''
      The program behind LosOS Login. `authelia` is Authelia with the
      LosOS look. `losos-login` is the box's own sign-in service and page,
      which keeps its sessions in a file of its own and needs no Redis. It
      signs people in with a name and a password; second factors and the
      terminal's sign-in still need Authelia.
    '';
  };
}
