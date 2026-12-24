# The web UI's typeface, one woff2 a weight: Slop Sans, an Inter that draws
# a red line under stock English phrases by itself. build.py adds the medium
# and semibold the release lacks and leaves out its passage scoring, so the
# files hold nothing under the scorer's own licence. Both fonts are under
# the SIL Open Font License, kept beside them.
#
# The version is in the file names because nginx lets a browser keep
# /assets/ for a year: a new release needs new names, here and in the
# stylesheets that name them.
{ pkgs }:
let
  release = "5773ac559bea48bc2d12abc88c2ef1474c092f9d"; # 3.100
  fetch =
    file: hash:
    pkgs.fetchurl {
      url = "https://raw.githubusercontent.com/context-dot-dev/slopsans/${release}/dist/${file}";
      inherit hash;
    };
  font = fetch "SlopSans.ttf" "sha256-X0ldIM5T5pZ2uJwarKnkHNaKwS7yjDiK6/5DACxa7sQ=";
  licence = fetch "OFL.txt" "sha256-XdVI0xqF91bgHWPgDX+vHjJBA+0+kQL8u6vyzC223Tk=";
in
pkgs.runCommand "losos-slop-sans-3.1"
  {
    nativeBuildInputs = [
      (pkgs.buildPackages.python3.withPackages (ps: [
        ps.fonttools
        ps.brotli
      ]))
    ];
  }
  ''
    mkdir $out
    cp ${licence} $out/slop-sans-3.1-OFL.txt
    for weight in 400 500 600; do
      python3 ${./build.py} ${font} ${pkgs.inter}/share/fonts/truetype/InterVariable.ttf \
        $weight $out/slop-sans-3.1-$weight.woff2 &
    done
    wait
    [ "$(ls $out/*.woff2 | wc -l)" = 3 ]
  ''
