/* On-device AI against the real Gemma 3 270M model.
 *
 * Runs only when Bun.env.LOSOS_ON_DEVICE_AI_DIR names a directory with
 * model.onnx, model.onnx_data and tokenizer.json
 *   (nix build .#losos-on-device-ai; LOSOS_ON_DEVICE_AI_DIR=result bun tests/on-device-ai-model.unit.ts)
 * otherwise prints why it skipped and exits 0.
 *
 * Tokeniser round trip on EN / DE / SK sentences, then ONNX Runtime's
 * WASM backend in Bun directly (not the worker): `generate()` on
 *   "What is the capital of France? Answer in one word."
 * at temperature 0, 16 new tokens, answer contains "Paris". */

import assert from "./assert.ts";

const dir = Bun.env.LOSOS_ON_DEVICE_AI_DIR;

if (dir === undefined || dir === "") {
  console.log("on-device ai model: skipped, LOSOS_ON_DEVICE_AI_DIR is not set (nix build .#losos-on-device-ai)");
  process.exit(0);
}

const modelFile = `${dir}/model.onnx`;
const modelDataFile = `${dir}/model.onnx_data`;
const tokenizerFile = `${dir}/tokenizer.json`;

const missing: string[] = [];
for (const file of [modelFile, modelDataFile, tokenizerFile]) if (!(await Bun.file(file).exists())) missing.push(file);
if (missing.length > 0) {
  console.log("on-device ai model: skipped, LOSOS_ON_DEVICE_AI_DIR is not set (nix build .#losos-on-device-ai)");
  process.exit(0);
}

const { GemmaTokenizer } = await import("../src/ai/on-device/tokenizer.ts");
const { generate } = await import("../src/ai/on-device/generate.ts");
const { gemmaPrompt } = await import("../src/ai/on-device/prompt.ts");

// ── tokeniser round trip ────────────────────────────────────────────────────

const tok = GemmaTokenizer.fromJson(JSON.parse(await Bun.file(tokenizerFile).text()));

const sentences = {
  EN: "The quick brown fox jumps over the lazy dog near the river bank.",
  DE: "Der schnelle braune Fuchs springt über den faulen Hund am Flussufer.",
  SK: "Rýchla hnedá líška preskakuje lenivého psa pri brehu rieky.",
};
for (const [lang, text] of Object.entries(sentences)) {
  const ids = tok.encode(text);
  const back = tok.decode(ids);
  assert.equal(back, text, `${lang} round trip`);
  console.log(`ok tokeniser ${lang}: ${ids.length} tokens, round trip`);
}

// ── one real generation ─────────────────────────────────────────────────────

const ort = await import("onnxruntime-web/wasm");
ort.env.wasm.numThreads = 1;
ort.env.wasm.proxy = false;
// In Bun there is no /ort/ server; read the runtime from node_modules.
const ortRoot = Bun.resolveSync("onnxruntime-web/package.json", import.meta.dir).replace(/package\.json$/, "dist");
ort.env.wasm.wasmPaths = `${ortRoot}/`;

const session = await ort.InferenceSession.create(new Uint8Array(await Bun.file(modelFile).arrayBuffer()), {
  executionProviders: ["wasm"],
  externalData: [{ path: "model_q4.onnx_data", data: new Uint8Array(await Bun.file(modelDataFile).arrayBuffer()) }],
});

const question = "What is the capital of France? Answer in one word.";
const prompt = gemmaPrompt(tok, { user: question });
const out = await generate(ort as unknown as Parameters<typeof generate>[0], session, {
  prompt,
  maxTokens: 16,
  temperature: 0,
});
const text = tok.decode(out);
console.log(`answer: ${JSON.stringify(text)}`);
assert.ok(text.includes("Paris"), `expected "Paris" in ${JSON.stringify(text)}`);
console.log("ok generate: Paris in 16 tokens at temperature 0");
await session.release();
console.log("on-device ai model: passed");
