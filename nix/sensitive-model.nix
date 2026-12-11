# Sensitive-topic suggestions' model, served at /sensitive/ by
# modules/super-duper-secure-messaging.nix when Super duper secure
# messaging mode and suggestions are on. Fetched and hashed here; nothing
# is downloaded on a box.
#
# multilingual-e5-small, MIT licence, intfloat / Microsoft:
#   https://huggingface.co/intfloat/multilingual-e5-small
# int8 ONNX (model_qint8_avx512_vnni), 118 MB; runs in the person's
# browser on ONNX Runtime's WebAssembly backend. Few-shot nearest
# neighbours over embeddings; multilingual. Pinned revision.
{ pkgs }:

let
  rev = "614241f622f53c4eeff9890bdc4f31cfecc418b3";
  baseUrl = "https://huggingface.co/intfloat/multilingual-e5-small/resolve/${rev}";
in
pkgs.linkFarm "losos-sensitive-model" [
  {
    name = "model.onnx";
    path = pkgs.fetchurl {
      url = "${baseUrl}/onnx/model_qint8_avx512_vnni.onnx";
      hash = "sha256-3Udt0MJRTpub6DrrOFP6wHY+C99KcWRUB1h9d8SKLYg=";
    };
  }
  {
    name = "tokenizer.json";
    path = pkgs.fetchurl {
      url = "${baseUrl}/onnx/tokenizer.json";
      hash = "sha256-C0Sp17UcPGJiZkDNoOLC9w/azcJbu9aAODadFOvfTDk=";
    };
  }
]
