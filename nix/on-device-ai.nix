# Gemma 3 270M instruction-tuned (Google), the onnx-community 4-bit ONNX
# export, served at /ai-model/ (modules/on-device-ai.nix):
#
#   model.onnx        the graph
#   model.onnx_data   the 4-bit weights, external data named model_q4.onnx_data
#   tokenizer.json    the Gemma BPE tokeniser
#   NOTICE            the Gemma Terms of Use notice, which travels with it
#
# Gemma is provided under and subject to the Gemma Terms of Use found at
# ai.google.dev/gemma/terms; redistribution carries the notice and the terms.
# Kept out of the admin UI package on purpose: three hundred and thirty
# megabytes of weights would change that package's hash and ride along in
# every copy of it. Each file is a fixed revision, fetched and hashed here;
# nothing is downloaded on a box.
{ pkgs }:
let
  model = "onnx-community/gemma-3-270m-it-ONNX";
  revision = "2dbbfdb1b59bd034eb959428c6a7da9dd7ea27f0";
  base = "https://huggingface.co/${model}/resolve/${revision}";

  # The instruction-tuned Gemma 3 270M, exported to ONNX with 4-bit weights
  # by onnx-community; the model itself is Google's, unmodified here.
  graph = pkgs.fetchurl {
    url = "${base}/onnx/model_q4.onnx";
    hash = "sha256-yzYVdGqYiDkwhQeTPU4FAf9pXnR6CgzhXA71MIP47FQ=";
  };
  weights = pkgs.fetchurl {
    url = "${base}/onnx/model_q4.onnx_data";
    hash = "sha256-JcShSvMvwQEakFBAdgJLDh9l+RXpaQtEpUhCANLiCFE=";
  };
  tokenizer = pkgs.fetchurl {
    url = "${base}/tokenizer.json";
    hash = "sha256-VdoTEr3x19j+jZ0bPu0ECGJhFJ5gNOCsP4xjO2f1qsg=";
  };

  notice = pkgs.writeText "on-device-ai-NOTICE" ''
    Gemma is provided under and subject to the Gemma Terms of Use found at ai.google.dev/gemma/terms

    Model: Gemma 3 270M instruction-tuned (${model}, revision ${revision},
    ONNX 4-bit export), unmodified.
  '';
in
pkgs.linkFarm "losos-on-device-ai" [
  {
    name = "model.onnx";
    path = graph;
  }
  {
    name = "model.onnx_data";
    path = weights;
  }
  {
    name = "tokenizer.json";
    path = tokenizer;
  }
  {
    name = "NOTICE";
    path = notice;
  }
]
