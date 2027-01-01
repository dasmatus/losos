# linux-firmware without the files no PC loads, for the medium and for the
# gateway it carries: 370 MB of it is for phone chips and for network
# switches, already compressed, and the medium has to stay under GitHub's
# 2 GiB. Graphics stays: without its file a card can go dark, and the
# gateway's sign-in key is on that screen.
{
  nixpkgs.overlays = [
    (_: prev: {
      linux-firmware =
        prev.runCommand "linux-firmware-pc-${prev.linux-firmware.version}"
          {
            # The processor microcode packages read the version.
            inherit (prev.linux-firmware) version meta;
          }
          ''
            cp -r --no-preserve=mode ${prev.linux-firmware} $out
            cd $out/lib/firmware
            # Snapdragon systems (ath10k to ath12k are its Wi-Fi cards, and
            # stay), Spectrum and Prestera switches, Layerscape boards.
            rm -r qcom mellanox mrvl/prestera dpaa2
            find . -xtype l -delete
          '';
    })
  ];
}
