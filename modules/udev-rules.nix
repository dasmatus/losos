# /etc/udev/rules.d as a real folder of links, not one link to the store.
#
# udevd looks for changed rules every 3 seconds while events arrive. systemd
# 258 and later remember a rule by the path it was listed under and compare
# that with the path behind the folder's link, so with NixOS's linked folder
# the two never match. udevd then stops its workers and reads every rule
# again, each time, and a slow box waits minutes for its network card.
# Remove this file when systemd compares the same path on both sides
# (udev_rules_should_reload in src/udev/udev-rules.c).
{ lib, ... }:

{
  # A source that ends in /* is NixOS's own way to link each file in it.
  options.environment.etc = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.submodule (
        { name, ... }:
        {
          options.source = lib.mkOption {
            apply = source: if name == "udev/rules.d" then "${source}/*" else source;
          };
        }
      )
    );
  };
}
