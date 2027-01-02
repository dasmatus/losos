# "Only show in": features whose code is in the tree before the release they
# are for. Each entry names an option or a group of `losos.*`, and the first
# release that shows it. Until nix/version.nix reaches that release, the
# settings pages leave it out and its switch stays off, whatever the box's
# modules/overrides.nix says (modules/only-show-in.nix). From then on the
# entry does nothing and can be removed.
#
#   "t3code" = "v1.2.0";            # losos.t3code.* and losos.t3code.enable
#   "chat.gifs.enable" = "v1.2.0";  # one switch
#
# Web pages say it where they are declared, with `onlyShowIn: "v1.2.0"`
# (admin-ui/app/src/lib/only-show-in.ts). docs/development.md has both.
{
}
