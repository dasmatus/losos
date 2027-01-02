# The LosOS release this tree is, spelled like its Git tag. The boot menus,
# the boot pictures, os-release, the console banners and `losos --version`
# show it, and every package and crate of LosOS has it as its version
# (nix/release.nix, Cargo.toml). The Release workflow makes no other tag.
#
# `bun .github/scripts/stamp-version.ts vX.Y.Z` moves it together with the
# files that repeat it. For a tag made by hand, .github/workflows/version.yml
# opens a pull request that moves them to the newest `v*` tag, on the tag's
# push and on every push to main that finds them behind. Such a tag is
# built with its own name anyway, because the jobs that build a release write
# the tag over this value first (.github/actions/stamp-release).
"v1.1.0"
