# The admin UI as it ships, without LosOS Diagrams' WebAssembly, which takes
# longer to build than a test to run: stand-ins replace its packages, so only
# /diagrams would fail, and a tiny stand-in replaces the nudity model.
{ pkgs, lososPkgs }:
let
  nudityStandIn = pkgs.runCommand "nudity-stand-in.onnx" {
    nativeBuildInputs = [ (pkgs.python3.withPackages (p: [ p.onnx ])) ];
  } "python3 ${./nudity-stand-in.py} $out";
in
lososPkgs.losos-admin-ui.overrideAttrs (old: {
  pname = "losos-admin-ui-without-lab";
  env = old.env // {
    LOSOS_NUDITY_MODEL = "${nudityStandIn}";
  };
  preBuild = ''
    for f in core-pkg/losos_lab_core virt-pkg/losos_lab_virt \
             render-pkg/webgpu/losos_lab_render render-pkg/webgl2/losos_lab_render; do
      mkdir -p "src/lab/$(dirname "$f")"
      echo 'export default function init() { throw new Error("not in this build"); } export class Lab {}' > "src/lab/$f.js"
      : > "src/lab/''${f}_bg.wasm"
    done
  '';
  buildPhase = ''
    runHook preBuild
    bun build.ts
    runHook postBuild
  '';
})
