This report lists system packages whose nixpkgs version is behind upstream. Each row names the nixpkgs attribute, the version the pin carries and the newest upstream release.

Carry a targeted override for each package marked **behind**, in one new file `modules/fresh-packages.nix`, imported from `modules/defaults.nix` (if the file is there already, change that one). Leave flake.nix alone: it is over the line limit and may not grow.
- Replace only the package the system itself uses, through the NixOS option that names it: `systemd.package`, `hardware.firmware` and the like. Never add a nixpkgs overlay: it would compile most of the system again on a small computer.
- Leave OpenSSH out, always: SSH on a box is a person's decision, and a change about it is refused.
- Leave a package out when no such option exists, or when an option would swap it for only part of the system, and say so under After.
- Take the new version with `overrideAttrs` (version and src). Write it so that it ends by itself: `if lib.versionOlder pkgs.NAME.version "NEW" then pkgs.NAME.overrideAttrs (...) else pkgs.NAME`.
- The end of this prompt shows how nixpkgs fetches each package. Use the same fetcher and keep its patches unless the new release holds them. You cannot know the new hash: write `sha256-1AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=` for the first one, `sha256-2AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=` for the second and so on. The script puts the real ones in.
- Filter a patch out by name (`patches = lib.filter (patch: !lib.hasInfix "NAME" (toString patch)) old.patches;`) when the failure says it was "previously applied": the new release holds it. When a patch fails in any other way you cannot mend it, since it is not here: take that package out again and keep the ones that build. A part of the list is a good result; say under After which packages are left and why.
- Give a Build line for each package you override, naming it through the option, such as `.#nixosConfigurations.install.config.systemd.package`.
- A new major version can change behaviour the box depends on. Search modules/ for what uses the package and say under How what you checked.
