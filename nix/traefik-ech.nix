# Traefik with Encrypted Client Hello, for an official edge
# (losos.edgeGateway.dns.ech). No released Traefik decrypts ECH yet; this is the head
# of traefik/traefik#13758, which adds the TLS options `echKeys` and
# `echDecryptOnlyKeys` (RFC 9934 PEM files) on TCP and HTTP/3 and
# `traefik ech generate`. Built the way nixpkgs builds Traefik — its
# package.nix's recipe, kept identical where the ECH branch does not change
# it — with the Go that the branch asks for (1.27; nixpkgs at the locked
# revision still builds Traefik with buildGo126Module). Drop this file for
# nixpkgs' own once a release carries the change.
#
# Not `traefik.override { buildGo126Module = buildGo127Module; }`: `.override`
# on the callPackage'd package merges into nixpkgs package.nix's *formal
# arguments*, so an attribute the file no longer takes is silently dropped —
# a nixpkgs bump that renames the Go builder (buildGo123Module →
# buildGo126Module → …) would have turned that into stock Traefik with no
# eval error, and an `echOn` edge serving a proxy that cannot decrypt ECH.
#
# The branch's webui/static holds only a placeholder (the release tarball
# nixpkgs uses carries the built dashboard), so this Traefik serves no
# dashboard. The edge never enables it.
{
  lib,
  fetchFromGitHub,
  buildGo127Module,
}:

let
  rev = "0a5dbf5ac7e0846b33cc7f16dab082dd37d50f3e";
  version = "3.7.13-ech-${builtins.substring 0 7 rev}";
in
buildGo127Module (finalAttrs: {
  pname = "traefik";
  inherit version;

  src = fetchFromGitHub {
    owner = "traefik";
    repo = "traefik";
    inherit rev;
    hash = "sha256-csc1/5lsAiXodZaTy9nyJgbQw+4WD8ayaNA4kA/h3KU=";
  };

  vendorHash = "sha256-Cufp+YM9eC9YDhDbTSlxV75w0jbBoouoyEiGF2Fy+PA=";

  proxyVendor = true;

  subPackages = [ "cmd/traefik" ];

  env.CGO_ENABLED = 0;

  preBuild = ''
    GOOS= GOARCH= go generate

    CODENAME=$(grep -Po "CODENAME \?=\s\K.+$" Makefile)

    ldflags="-s"
    ldflags+=" -w"
    ldflags+=" -X github.com/traefik/traefik/v${lib.versions.major finalAttrs.version}/pkg/version.Version=${finalAttrs.version}"
    ldflags+=" -X github.com/traefik/traefik/v${lib.versions.major finalAttrs.version}/pkg/version.Codename=$CODENAME"
  '';

  # Upstream's unit suite builds every package's tests a second time,
  # several GB of build cache for a binary its own CI already ran them
  # on; nix/tests/edge-dns.nix checks this build's ECH handshake, and
  # nixpkgs' nixosTests.traefik tests nixpkgs' Traefik, not this one.
  doCheck = false;

  meta = {
    homepage = "https://traefik.io";
    description = "Traefik with Encrypted Client Hello, from its ECH branch";
    license = lib.licenses.mit;
    mainProgram = "traefik";
  };
})
