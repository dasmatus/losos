/* The generation loop, pure but for ONNX Runtime: greedy is not good for a
 * tiny model, so sampling is temperature + top_k + top_p with a seedable
 * RNG. Gemma 3 270M, 18 layers, one key/value head per layer, head dim
 * 256, vocab 262144; the KV cache is float32. Greedy is temperature 0.
 *
 * Both the worker (worker.ts) and tests/on-device-ai-model.unit.ts call
 * this; it takes an ONNX Runtime module and an open session. */

import type { InferenceSession, Tensor } from "onnxruntime-web/wasm";

/** Gemma 3 270M's layers; past_key_values.{0..17}.key / .value. */
export const LAYERS = 18;
/** num_key_value_heads. */
export const KV_HEADS = 1;
/** head_dim. */
export const HEAD_DIM = 256;
/** vocab. */
export const VOCAB = 262144;

/* EOS ids; <end_of_turn> is what a chat turn ends on. */
export const STOP_IDS = [1, 106];

export const DEFAULT_MAX_TOKENS = 256;
export const DEFAULT_TEMPERATURE = 0.7;
export const DEFAULT_TOP_K = 40;
export const DEFAULT_TOP_P = 0.95;

/** An ONNX Runtime module (onnxruntime-web/wasm or /webgpu). */
export type Ort = typeof import("onnxruntime-web/wasm");

export interface GenerateOptions {
  /** The prompt, specials as ids; `gemmaPrompt`. */
  prompt: number[];
  /** Max new tokens. */
  maxTokens?: number;
  /** Sampling temperature; 0 is greedy. */
  temperature?: number;
  /** Keep the k likeliest tokens; 0 keeps all. */
  topK?: number;
  /** Nucleus: keep the likeliest tokens up to this cumulative mass. */
  topP?: number;
  /** Seed for the RNG. */
  seed?: number;
  /** A random source returning [0,1); `seed` builds one when absent. */
  rng?: () => number;
  /** Called with each new token id as it is chosen. */
  onToken?: (id: number, generated: number[]) => void;
  /** Checked before each token; stopping keeps what was made. */
  shouldCancel?: () => boolean;
}

/* A small seeded RNG (mulberry32). */
export function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/* The ids generated after `prompt`, `maxTokens` at most, stopping on EOS. */
export async function generate(ort: Ort, session: InferenceSession, options: GenerateOptions): Promise<number[]> {
  const maxTokens = options.maxTokens ?? DEFAULT_MAX_TOKENS;
  const temperature = options.temperature ?? DEFAULT_TEMPERATURE;
  const topK = options.topK ?? DEFAULT_TOP_K;
  const topP = options.topP ?? DEFAULT_TOP_P;
  const rng = options.rng ?? mulberry32(options.seed ?? 0x5eed);
  const generated: number[] = [];

  // Which inputs this session wants; position_ids only if it names it.
  const inputNames = session.inputNames;
  const wantsPositionIds = inputNames.includes("position_ids");

  // Layers this session actually carries, else the model's 18.
  let layers = LAYERS;
  const found: number[] = [];
  for (const name of inputNames) {
    const m = /^past_key_values\.(\d+)\.key$/.exec(name);
    if (m !== null) found.push(Number(m[1]));
  }
  if (found.length > 0) layers = Math.max(...found) + 1;

  let past = emptyPast(ort, layers);
  let pastLength = 0;
  let step = options.prompt.slice(); // ids to feed this step

  try {
    while (generated.length < maxTokens) {
      if (options.shouldCancel?.() === true) break;
      const seq = step.length;
      if (seq === 0) break;

      const ids = new BigInt64Array(seq);
      for (const [i, id] of step.entries()) ids[i] = BigInt(id);
      const inputIds = new ort.Tensor("int64", ids, [1, seq]);
      const mask = new ort.Tensor("int64", new BigInt64Array(pastLength + seq).fill(1n), [1, pastLength + seq]);
      const feeds: Record<string, Tensor> = { input_ids: inputIds, attention_mask: mask, ...past };
      let positionIds: Tensor | null = null;
      if (wantsPositionIds) {
        const pos = new BigInt64Array(seq);
        for (let i = 0; i < seq; i += 1) pos[i] = BigInt(pastLength + i);
        positionIds = new ort.Tensor("int64", pos, [1, seq]);
        feeds["position_ids"] = positionIds;
      }

      const outputs = await session.run(feeds);
      inputIds.dispose();
      mask.dispose();
      positionIds?.dispose();

      const logitsOut = outputs["logits"];
      if (logitsOut === undefined) throw new Error("the model returned no logits");
      const logits = logitsOut.data as Float32Array;
      const vocab = logits.length / seq; // [1, seq, vocab]; only the last position matters
      const at = (seq - 1) * vocab;
      const last = logits.subarray(at, at + vocab);

      const choice = sample(last, { temperature, topK, topP }, rng);

      // Release the old cache; keep `present.*`, drop `logits`.
      for (const tensor of Object.values(past)) tensor.dispose();
      past = {};
      for (let i = 0; i < layers; i += 1) {
        const key = outputs[`present.${i}.key`];
        const value = outputs[`present.${i}.value`];
        if (key !== undefined) past[`past_key_values.${i}.key`] = key;
        if (value !== undefined) past[`past_key_values.${i}.value`] = value;
      }
      logitsOut.dispose();

      pastLength += seq;
      if (STOP_IDS.includes(choice)) break;
      generated.push(choice);
      options.onToken?.(choice, generated);
      step = [choice];
    }
  } finally {
    for (const tensor of Object.values(past)) {
      try {
        tensor.dispose();
      } catch {
        // Freed already.
      }
    }
  }
  return generated;
}

/* An empty KV cache: [1, KV_HEADS, 0, HEAD_DIM] per layer, key and value. */
function emptyPast(ort: Ort, layers: number): Record<string, Tensor> {
  const past: Record<string, Tensor> = {};
  for (let i = 0; i < layers; i += 1) {
    past[`past_key_values.${i}.key`] = new ort.Tensor("float32", new Float32Array(0), [1, KV_HEADS, 0, HEAD_DIM]);
    past[`past_key_values.${i}.value`] = new ort.Tensor("float32", new Float32Array(0), [1, KV_HEADS, 0, HEAD_DIM]);
  }
  return past;
}

export interface Sampling {
  temperature: number;
  topK: number;
  topP: number;
}

/* One token from `logits`, temperature + top_k + top_p. Temperature 0 is
 * greedy. `rng` returns [0,1). */
export function sample(logits: Float32Array, { temperature, topK, topP }: Sampling, rng: () => number): number {
  let best = 0;
  for (let i = 1; i < logits.length; i += 1) if ((logits[i] ?? -Infinity) > (logits[best] ?? -Infinity)) best = i;
  if (temperature <= 0) return best;

  // Candidates, likeliest first.
  const scaled: { id: number; logit: number }[] = [];
  for (let i = 0; i < logits.length; i += 1) {
    const v = logits[i];
    if (v === undefined || !Number.isFinite(v)) continue;
    scaled.push({ id: i, logit: v / temperature });
  }
  if (scaled.length === 0) return best;
  scaled.sort((a, b) => b.logit - a.logit);
  let pool = scaled;
  if (topK > 0 && pool.length > topK) pool = pool.slice(0, topK);
  if (topP > 0 && topP < 1) {
    // Nucleus: keep the likeliest until the mass reaches topP, at least one.
    const max = pool[0]?.logit ?? 0;
    let sum = 0;
    const weights = pool.map((c) => Math.exp(c.logit - max));
    for (const w of weights) sum += w;
    let kept = 0;
    let mass = 0;
    while (kept < pool.length) {
      mass += (weights[kept] ?? 0) / sum;
      kept += 1;
      if (mass >= topP) break;
    }
    pool = pool.slice(0, kept);
  }
  // Sample from what is left.
  const max = pool[0]?.logit ?? 0;
  let total = 0;
  const weights = pool.map((c) => {
    const w = Math.exp(c.logit - max);
    total += w;
    return w;
  });
  if (total <= 0) return pool[0]?.id ?? best;
  let r = rng() * total;
  for (const [i, c] of pool.entries()) {
    r -= weights[i] ?? 0;
    if (r <= 0) return c.id;
  }
  return pool[pool.length - 1]?.id ?? best;
}
