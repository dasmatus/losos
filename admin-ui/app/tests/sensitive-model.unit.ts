/* The decision on tests/fixtures/sensitive/evalset.json, rules then the e5
 * model: at least 85% of grounded messages caught, at most 10% of everyday
 * ones flagged, median under 100 ms after warm-up. Skipped without the model:
 *   LOSOS_SENSITIVE_MODEL_DIR=/path/to/e5 bun tests/sensitive-model.unit.ts */

import assert from './assert.ts';
import { combinedDetector } from '../src/chat/sensitive/detector.ts';
import { openClassifier } from '../src/chat/sensitive/model.ts';

const dir = Bun.env.LOSOS_SENSITIVE_MODEL_DIR ?? "";
if (dir === "") console.log("sensitive-model: skipped (LOSOS_SENSITIVE_MODEL_DIR unset)");
else await measure(dir);

async function measure(dir: string): Promise<void> {
  const ort = await import('onnxruntime-web/wasm');
  ort.env.wasm.numThreads = 1;
  ort.env.wasm.proxy = false;
  ort.env.wasm.wasmPaths = Bun.resolveSync("onnxruntime-web/package.json", import.meta.dir).replace(/package\.json$/, "dist/");
  const file = (url: string) => `${dir}/${url.endsWith("model.onnx") ? "model.onnx" : "tokenizer.json"}`;
  const classifier = await openClassifier("/sensitive", ort, async (url) => new Uint8Array(await Bun.file(file(url)).arrayBuffer()));
  const model = { detect: async (text: string) => { const label = await classifier.classify(text); return label === "none" ? null : label; } };
  const decide = combinedDetector({ modelAllowed: () => true, model });
  const evalset = (await Bun.file(`${import.meta.dir}/fixtures/sensitive/evalset.json`).json()) as [string, string][];
  await decide.detect("warm-up message");

  let caught = 0, grounded = 0, alarms = 0, everyday = 0;
  const timings: number[] = [];
  for (const [expected, text] of evalset) {
    const start = performance.now();
    const found = (await decide.detect(text)) ?? "none";
    timings.push(performance.now() - start);
    if (expected === "none") {
      everyday += 1;
      if (found !== "none") { alarms += 1; console.log(`  flagged as ${found}: ${text}`); }
    } else {
      grounded += 1;
      if (found !== "none") caught += 1;
      else console.log(`  missed ${expected}: ${text}`);
    }
  }
  timings.sort((a, b) => a - b);
  const median = timings[Math.floor(timings.length / 2)] ?? 0;
  console.log(`sensitive-model: caught ${caught}/${grounded}, flagged ${alarms}/${everyday} everyday, median ${median.toFixed(1)} ms`);
  assert.ok(caught / grounded >= 0.85, `caught ${caught}/${grounded} < 85%`);
  assert.ok(alarms / everyday <= 0.1, `flagged ${alarms}/${everyday} > 10%`);
  assert.ok(median < 100, `median ${median.toFixed(1)} ms >= 100 ms`);
}
