# The sound LosOS Chat plays while a call rings (render.py): a phonk loop
# built from code when the UI is built. numpy and scipy with fixed seeds, so
# every build gives the same samples and no recording is in the repository.
{ pkgs }:
pkgs.runCommand "losos-ringtone.wav"
  {
    nativeBuildInputs = [
      (pkgs.buildPackages.python3.withPackages (ps: [
        ps.numpy
        ps.scipy
      ]))
    ];
  }
  ''
    python3 ${./.}/render.py $out
  ''
