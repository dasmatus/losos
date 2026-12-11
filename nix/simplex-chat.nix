# SimpleX Chat CLI 7.1.7 (simplex-chat), the backend of Super duper secure
# messaging mode (modules/super-duper-secure-messaging.nix).
#
# nixpkgs only has simplex-chat-desktop (an AppImage), no CLI. The upstream
# release binary, pinned per system with its SRI hash; a dynamically linked
# ELF needing libm, zlib, libcrypto (openssl), gmp, zstd and libc, patched
# with autoPatchelfHook against nixpkgs. Not in nixpkgs; bump version and
# hashes together.
{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
  openssl,
  gmp,
  zstd,
}:

let
  version = "7.1.7";
  baseUrl = "https://github.com/simplex-chat/simplex-chat/releases/download/v${version}";
  sources = {
    x86_64-linux = {
      url = "${baseUrl}/simplex-chat-ubuntu-24_04-x86_64";
      hash = "sha256-gyZ80arQ6r32K0MdlqdzK6bxQEfmT07at61JYy9uyyc=";
    };
    aarch64-linux = {
      url = "${baseUrl}/simplex-chat-ubuntu-24_04-aarch64";
      hash = "sha256-fwrSWP6ca3ol8hk27unPVyzmh95YXT5KUFfA5eqUa6U=";
    };
  };
  system = stdenv.hostPlatform.system;
  source =
    sources.${system}
      or (throw "simplex-chat: no release binary for ${system}; supported: x86_64-linux aarch64-linux");
in
stdenv.mkDerivation {
  pname = "simplex-chat";
  inherit version;

  src = fetchurl { inherit (source) url hash; };

  dontUnpack = true;

  nativeBuildInputs = [ autoPatchelfHook ];

  buildInputs = [
    zlib
    openssl
    gmp
    zstd
  ];

  installPhase = ''
    runHook preInstall
    install -Dm755 "$src" "$out/bin/simplex-chat"
    runHook postInstall
  '';

  meta = {
    description = "SimpleX Chat CLI: private, secure messaging with no user identifiers";
    homepage = "https://simplex.chat/";
    license = lib.licenses.agpl3Only;
    mainProgram = "simplex-chat";
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
    ];
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
  };
}
