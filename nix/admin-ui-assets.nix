# The files the admin UI build copies into its output (admin-ui/app/build.ts):
# the two call models, the ringtone and the typeface.
#
# Each is its own derivation (and its own flake package in packages.nix), so
# the cache publish can store it on its own. Copied into losos-admin-ui's
# output, a file like these leaves no store-path reference behind, and the
# publish (proxy-push, which walks references) then never carries it: an
# install that had to build the UI instead of substituting it died fetching
# the segmenter model from a network that could not reach Google (#2224).
# losos-basic-classes is a package for the same reason.
#
# The installer pre-downloads the two models during its format step
# (backend/installer-core models.rs mirrors the urls and hashes here).
{ pkgs }:
{
  # The person segmenter behind a call's black background
  # (src/calls/background.ts): MediaPipe's selfie segmenter, Apache-2.0,
  # copied beside the chat page.
  segmenterModel = pkgs.fetchurl {
    url = "https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_segmenter/float16/1/selfie_segmenter.tflite";
    hash = "sha256-GRrJUprlBu4L7vprLJRaFy2rnQfR6AKikKTkA4ImZYs=";
  };

  # The nudity warning (src/lib/nudity.ts): Marqo's nsfw-image-detection-384
  # (Apache-2.0), exported to ONNX at a fixed revision. The export's report
  # gives the largest logit difference against PyTorch as 7e-7. Copied to
  # nudity/model.onnx and only fetched by a page that turned the warning on.
  nudityModel = pkgs.fetchurl {
    url = "https://huggingface.co/KanariKanaru/nsfw-image-detection-384-onnx/resolve/8edc47eedf74b30fd379673bc202fe3b754b1538/model.onnx";
    hash = "sha256-6TUOV2YIr+S1egif/rDrr6E4nNzqSILdYd8oxF8cJNI=";
  };

  # The sound a call rings with, rendered by the build (nix/ringtone).
  ringtone = import ./ringtone { inherit pkgs; };

  # The typeface (src/styles/type.css, nix/slop-sans).
  fonts = import ./slop-sans { inherit pkgs; };
}
