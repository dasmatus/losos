# LosOS Login's logo and favicon, as one store path. LosOS Login itself
# (modules/login.nix) takes the admin SPA's tokens.css and the salmon
# straight from the tree, so nothing on the box reads this package; it is
# exported as `losos-themes` (nix/packages.nix) so the rasters can be built
# and checked on their own. LosOS Cloud's and LosOS Repos's pages are the
# admin UI's own and need nothing here.
#
# The logos are brand/losos-cloud.svg and brand/losos-repos.svg, drawn by
# brand/marks.py around the salmon (a live coho salmon cut out of a NOAA
# Fisheries photo, kept in losos-project/common, see brand/CREDITS.md; the
# SVGs embed it as a data: URI so each stands alone). LosOS Login's logo is
# the salmon itself, the copy marks.py keeps in the SPA's assets.
# The favicon's rasters are rendered from those SVGs here, so they cannot
# fall out of step with them.
#
# Layout of the output:
#
#   login/                     LosOS Login's logo and favicon
{ pkgs }:

let
  brand = ./brand;
  salmon = ../app/assets/images/salmon.png;

  # Rasters: <size> <svg> <out>. rsvg-convert draws the embedded salmon
  # through gdk-pixbuf; ImageMagick only packs already-rendered PNGs into
  # the .ico, so its own SVG renderer is never involved.
  render = size: svg: out: ''
    install -d "$(dirname "${out}")"
    rsvg-convert -w ${toString size} -h ${toString size} ${svg} -o "${out}"
  '';

  package =
    pkgs.runCommand "losos-themes"
      {
        nativeBuildInputs = [
          pkgs.librsvg
          pkgs.imagemagick
        ];
      }
      ''
        # The sign-in page's logo and favicon.
        au="$out/login"
        install -Dm0644 ${salmon} "$au/logo.png"
        ${render 16 "${brand}/losos-cloud.svg" "au-16.png"}
        ${render 32 "${brand}/losos-cloud.svg" "au-32.png"}
        ${render 48 "${brand}/losos-cloud.svg" "au-48.png"}
        magick au-16.png au-32.png au-48.png "$au/favicon.ico"
      '';
in
{
  inherit package;
}
