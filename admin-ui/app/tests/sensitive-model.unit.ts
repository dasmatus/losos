/* The e5 classifier on tests/fixtures/sensitive/evalset.json: at least 85%
 * right, median under 100 ms after warm-up. Skipped without the model:
 *   LOSOS_SENSITIVE_MODEL_DIR=/path/to/e5 bun tests/sensitive-model.unit.ts */

import assert from './assert.ts';
import type { ModelFileLoader } from '../src/chat/sensitive/fetch.ts';
import { openClassifier } from '../src/chat/sensitive/model.ts';

const dir = Bun.env.LOSOS_SENSITIVE_MODEL_DIR ?? "";
if (dir === "") console.log("sensitive-model: skipped (LOSOS_SENSITIVE_MODEL_DIR unset)");
else await measure(dir);

async function measure(dir: string): Promise<void> {
  const ort = await import('onnxruntime-web/wasm');
  ort.env.wasm.numThreads = 1;
  ort.env.wasm.proxy = false;
  // The wasm build works under Bun; point it at the package's own files.
  ort.env.wasm.wasmPaths = Bun.resolveSync("onnxruntime-web/package.json", import.meta.dir).replace(/package\.json$/, "dist/");

  const readModelFile: ModelFileLoader = async (url) => {
    const name = url.endsWith("model.onnx") ? "model.onnx" : "tokenizer.json";
    return new Uint8Array(await Bun.file(`${dir}/${name}`).arrayBuffer());
  };

  const classifier = await openClassifier("/sensitive", ort, readModelFile);

  const evalset = (await Bun.file(`${import.meta.dir}/fixtures/sensitive/evalset.json`).json()) as [string, string][];
  assert.ok(Array.isArray(evalset) && evalset.length > 0, 'evalset.json has pairs');

  // Warm-up (model load + example embedding already done; run one message).
  await classifier.classify("warm-up message");

  let correct = 0;
  const timings: number[] = [];
  const wrong: [string, string, string][] = [];
  for (const [expected, text] of evalset) {
    const start = performance.now();
    const actual = await classifier.classify(text);
    const ms = performance.now() - start;
    timings.push(ms);
    if (actual === expected) correct += 1;
    else wrong.push([expected, actual, text]);
  }

  timings.sort((a, b) => a - b);
  const median = timings[Math.floor(timings.length / 2)] ?? 0;
  const accuracy = correct / evalset.length;

  console.log(`sensitive-model: ${correct}/${evalset.length} correct, accuracy ${(accuracy * 100).toFixed(1)}%`);
  console.log(`sensitive-model: median ${median.toFixed(1)} ms per message after warm-up (n=${timings.length})`);
  console.log(`sensitive-model: total ${timings.reduce((a, b) => a + b, 0).toFixed(0)} ms`);
  if (wrong.length > 0) {
    console.log('misclassified:');
    for (const [expected, actual, text] of wrong) console.log(`  expected=${expected} actual=${actual}  ${text}`);
  }

  assert.ok(accuracy >= 0.85, `accuracy ${(accuracy * 100).toFixed(1)}% < 85%`);
  assert.ok(median < 100, `median ${median.toFixed(1)} ms >= 100 ms`);
}
