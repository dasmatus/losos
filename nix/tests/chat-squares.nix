# Pictures for the nudity warning's stand-in model (nudity-stand-in.py): red
# ones are flagged, green ones are not.
{ pkgs }:
pkgs.runCommand "chat-test-squares" { nativeBuildInputs = [ pkgs.imagemagick ]; } ''
  mkdir $out
  magick -size 480x320 xc:'#d01010' $out/red.png
  magick -size 480x320 xc:'#10b030' $out/green.png
''
