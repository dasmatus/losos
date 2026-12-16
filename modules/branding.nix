# What a LosOS system calls itself: LosOS and its release tag.
#
# Imported by both systems; modules/live-branding.nix adds what only the
# installer medium shows. The salmon, the palette and the pictures drawn
# from them come from losos-project/common (losos.common.branding); the
# GRUB theme here is LosOS's own. The tag comes from nix/version.nix and is the
# system label, so the boot menu entries, the toplevel's store name and the
# console banners carry it. os-release keeps NixOS's VERSION and VERSION_ID
# and adds the tag as IMAGE_VERSION.
#
# On the installed box the os-release ID stays `nixos`: switch-to-configuration
# and other tools compare it, and nothing an owner sees depends on it.
# Internal names stay too: the `nixos` user, /etc/nixos, the kernel's
# version string and the boot units nixpkgs names after itself ("NixOS
# Activation").
{
  config,
  lib,
  pkgs,
  ...
}:

let
  inherit (config.system.nixos) release;
  version = import ../nix/version.nix;
  inherit (config.losos.common.branding) art palette;
  inherit (palette)
    ground
    ink
    muted
    accent
    ;

  # "#rrggbb" as the "r;g;b" a terminal escape wants.
  rgb =
    hex:
    lib.concatMapStringsSep ";" (i: toString (lib.fromHexString (builtins.substring i 2 hex))) [
      1
      3
      5
    ];

  # The boot menu in the lower half of the screen, under the logo. GRUB
  # stretches the background to its 1024x768 mode (gfxmodeBios).
  grubTheme = pkgs.writeText "theme.txt" ''
    title-text: ""
    desktop-image: "background.png"
    desktop-color: "${ground}"

    + boot_menu {
      left = 22%
      width = 56%
      top = 50%
      height = 32%
      item_font = "DejaVu Sans Regular 16"
      selected_item_font = "DejaVu Sans Bold 16"
      item_color = "${ink}"
      selected_item_color = "${ground}"
      selected_item_pixmap_style = "select_*.png"
      item_height = 32
      item_padding = 12
      item_spacing = 6
      icon_width = 0
      icon_height = 0
      item_icon_space = 0
      scrollbar = false
    }

    + label {
      left = 0
      width = 100%
      top = 88%
      align = "center"
      id = "__timeout__"
      text = "Starting in %d s"
      color = "${muted}"
      font = "DejaVu Sans Regular 14"
    }
  '';

  # The salmon, the name and the tag above the menu.
  grubBackground = art.card {
    name = "losos-grub-background.png";
    size = "1024x768";
    inherit ground;
    box = "280x190";
    top = 70;
    lines = [
      {
        text = "LosOS";
        y = 272;
        size = 52;
        colour = ink;
        bold = true;
      }
      {
        text = version;
        y = 344;
        size = 18;
        colour = muted;
      }
    ];
  };

  # The GRUB theme an installed box boots with on a BIOS machine.
  grub =
    pkgs.runCommand "losos-grub-theme"
      {
        nativeBuildInputs = [
          pkgs.imagemagick
          pkgs.grub2
        ];
      }
      ''
        mkdir $out
        cp ${grubBackground} $out/background.png

        # The highlight behind the selected entry, as GRUB's nine-piece box.
        for piece in c n s e w ne nw se sw; do
          magick -size 4x4 xc:'${accent}' PNG24:$out/select_$piece.png
        done

        grub-mkfont -s 16 -r 0x20-0x17F -o $out/dejavu-regular-16.pf2 ${art.typeface.regular}
        grub-mkfont -s 14 -r 0x20-0x17F -o $out/dejavu-regular-14.pf2 ${art.typeface.regular}
        grub-mkfont -s 16 -r 0x20-0x17F -o $out/dejavu-bold-16.pf2 ${art.typeface.bold}
        cp ${grubTheme} $out/theme.txt
      '';
in
{
  # The boot menu entries (systemd-boot, GRUB, syslinux) and os-release NAME.
  system.nixos.distroName = "LosOS";
  system.nixos.label = version;
  system.image.version = version;
  system.nixos.extraOSReleaseArgs = {
    # systemd's "Welcome to …" line, in stage 1 and stage 2.
    PRETTY_NAME = lib.mkDefault "LosOS ${version}, built on NixOS ${release}";
    # The name in that line, in the accent colour.
    ANSI_COLOR = "1;38;2;${rgb accent}";
    HOME_URL = "https://github.com/dasmatus/losos";
  };

  # The banner agetty prints above the login prompt (tty2 to tty6 on the
  # box; tty1 is modules/console.nix). Above nixpkgs' mkDefault, below a
  # plain definition such as the installer's.
  services.getty.greetingLine = lib.mkOverride 900 ''<<< LosOS ${version}, built on NixOS ${release} (\m) - \l >>>'';

  # The console's sixteen colours, on the same palette: the dark ground and
  # light text, and the accent wash where the stock palette has blue, which
  # is the panel behind the tty1 banner (modules/console.nix). Normal, then
  # bright: black red green yellow blue magenta cyan white.
  console.colors = [
    "0a0e12"
    "d1756c"
    "4fa583"
    "c79a3e"
    "0d2a2f"
    "a58bc4"
    "3a909b"
    "e2e8ee"
    "6b7986"
    "e8958d"
    "6fc29f"
    "dbb35e"
    "6cc6d2"
    "c3aee0"
    "48b3c0"
    "ffffff"
  ];

  # GRUB is the box's loader on a BIOS machine (modules/boot.nix). systemd-boot,
  # the UEFI one, shows text only and takes its entry titles from distroName.
  boot.loader.grub = {
    theme = grub;
    splashImage = "${grub}/background.png";
    backgroundColor = ground;
  };
}
