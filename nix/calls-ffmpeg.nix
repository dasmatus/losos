# ffmpeg as LosOS calls run it for podcast mode (modules/calls.nix): last in
# line for the processor. At the SFU's own priority it took both cores of a
# small box, and the call lost its people a minute into the stream.
{ pkgs }:

pkgs.writeShellScript "losos-calls-ffmpeg" ''
  exec ${pkgs.coreutils}/bin/nice -n 19 ${pkgs.ffmpeg-headless}/bin/ffmpeg "$@"
''
