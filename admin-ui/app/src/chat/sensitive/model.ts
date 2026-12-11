/* multilingual-e5-small, int8 ONNX, in-browser sensitive-topic matching.
 *
 * Few-shot nearest neighbours over the labelled examples in examples.json:
 * embed `query: ` + text (truncate to 256 tokens; int64 input_ids,
 * attention_mask, token_type_ids; output last_hidden_state), mean-pool over
 * the attention mask, L2-normalise; answer the label with the largest summed
 * cosine over the top-3 neighbours. The core (tokenize -> tensors -> pooling
 * -> kNN) is pure; `run(feeds)` is injected.
 *
 * Model files: `${base}/model.onnx` + `${base}/tokenizer.json`, fetched
 * lazily, kept in the Cache API ("losos-sensitive-v1"); ORT WebAssembly,
 * one thread, runtime files at /ort/. */

import type { SensitiveLabel } from "./detector";
import { CATEGORY_NAMES } from "./detector";
import { tokenizerFromJson, type UnigramTokenizer, MAX_LENGTH } from "./tokenizer";
import examplesJson from "./examples.json";

/* ------------------------------------------------------- file fetching */

const CACHE = "losos-sensitive-v1";

export type Progress = (loaded: number, total: number) => void;

async function cache(): Promise<Cache | null> {
  try {
    return await caches.open(CACHE);
  } catch {
    // Private windows and blocked site data refuse the Cache API.
    return null;
  }
}

/* The bytes at `url`, from the cache when this page has them. */
export async function fetchBytes(url: string, progress?: Progress): Promise<Uint8Array<ArrayBuffer>> {
  const store = await cache();
  const hit = await store?.match(url);
  const response = hit ?? (await fetch(url, { credentials: "same-origin" }));
  if (!response.ok) throw new Error(`${url}: ${response.status}`);
  if (hit === undefined && store !== null) {
    // Cached from a copy, so reading the body below does not consume it.
    await store.put(url, response.clone()).catch(() => undefined);
  }
  const total = Number(response.headers.get("content-length") ?? 0);
  if (response.body === null || progress === undefined) return new Uint8Array(await response.arrayBuffer());
  const reader = response.body.getReader();
  const parts: Uint8Array[] = [];
  let loaded = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    loaded += value.length;
    progress(loaded, total);
  }
  const out = new Uint8Array(new ArrayBuffer(loaded));
  let at = 0;
  for (const p of parts) {
    out.set(p, at);
    at += p.length;
  }
  return out;
}

/** Injectable file reading (Bun has no Cache API; tests read from disk). */
export type ModelFileLoader = (url: string) => Promise<Uint8Array<ArrayBuffer>>;

const fetchModelFile: ModelFileLoader = (url) => fetchBytes(url);

/* ------------------------------------------------------------ embedding */

/** int64 tensor feeds, ORT's `int64` + BigInt64Array. */
export interface Int64Tensor {
  data: BigInt64Array;
  dims: number[];
}

export type Feeds = Record<string, Int64Tensor>;

export interface HiddenState {
  data: Float32Array | number[];
  dims?: number[];
}

export type Run = (feeds: Feeds) => Promise<Record<string, HiddenState>>;

export const QUERY_PREFIX = "query: ";

/** The model's inputs for `tokens`, no padding. */
export function feedsForIds(tokens: number[]): Feeds {
  const n = tokens.length;
  const inputIds = new BigInt64Array(n);
  const attentionMask = new BigInt64Array(n);
  const tokenTypeIds = new BigInt64Array(n);
  for (let i = 0; i < n; i++) {
    inputIds[i] = BigInt(tokens[i] ?? 0);
    attentionMask[i] = 1n;
    tokenTypeIds[i] = 0n;
  }
  return {
    input_ids: { data: inputIds, dims: [1, n] },
    attention_mask: { data: attentionMask, dims: [1, n] },
    token_type_ids: { data: tokenTypeIds, dims: [1, n] },
  };
}

/** Prefix + text, truncated to MAX_LENGTH tokens, as model feeds. */
export function textToFeeds(text: string, tokenizer: UnigramTokenizer, prefix: string = QUERY_PREFIX): Feeds {
  const ids = tokenizer.encode(prefix + text, MAX_LENGTH);
  return feedsForIds(ids);
}

/** Mean-pool `last_hidden_state` over the attention mask; L2-normalise. */
export function poolAndNormalize(output: HiddenState, attentionMask: readonly (bigint | number)[]): number[] {
  const data = output.data;
  const seqLen = attentionMask.length;
  const hiddenSize = output.dims?.[2] ?? (seqLen > 0 ? Math.floor(data.length / seqLen) : data.length);
  const pooled = new Array<number>(hiddenSize).fill(0);
  let counted = 0;
  if (hiddenSize <= 0 || data.length < hiddenSize) return pooled;
  let taken = 0;
  for (let i = 0; i < seqLen; i++) {
    const maskBit = attentionMask[i] ?? 0;
    const on = typeof maskBit === "bigint" ? maskBit !== 0n : maskBit !== 0;
    if (!on) continue;
    const base = i * hiddenSize;
    if (base + hiddenSize > data.length) break;
    for (let j = 0; j < hiddenSize; j++) pooled[j]! += Number(data[base + j] ?? 0);
    taken += 1;
  }
  counted = taken;
  if (counted > 0) for (let j = 0; j < hiddenSize; j++) pooled[j]! /= counted;
  let norm = 0;
  for (const x of pooled) norm += x * x;
  norm = Math.sqrt(norm);
  if (norm > 0) for (let j = 0; j < pooled.length; j++) pooled[j]! /= norm;
  return pooled;
}

/** Embed `text` (with the query prefix); pure given `run`. */
export async function embed(text: string, tokenizer: UnigramTokenizer, run: Run, prefix: string = QUERY_PREFIX): Promise<number[]> {
  const feeds = textToFeeds(text, tokenizer, prefix);
  const result = await run(feeds);
  const hidden = result["last_hidden_state"] ?? result[Object.keys(result)[0] ?? ""];
  if (hidden === undefined) throw new Error("no last_hidden_state");
  const attentionMask = Array.from(feeds["attention_mask"]?.data ?? []);
  return poolAndNormalize(hidden, attentionMask);
}

/* ---------------------------------------------------------------- kNN */

export interface Neighbour {
  label: SensitiveLabel;
  vector: number[];
}

function cosine(a: readonly number[], b: readonly number[]): number {
  let dot = 0;
  let na = 0;
  let nb = 0;
  const n = Math.min(a.length, b.length);
  for (let i = 0; i < n; i++) {
    const x = a[i] ?? 0;
    const y = b[i] ?? 0;
    dot += x * y;
    na += x * x;
    nb += y * y;
  }
  if (na === 0 || nb === 0) return 0;
  return dot / (Math.sqrt(na) * Math.sqrt(nb));
}

/** The label with the largest summed cosine over the top-`k` neighbours. */
export function knn(query: readonly number[], neighbours: readonly Neighbour[], k: number = 3): SensitiveLabel {
  if (neighbours.length === 0 || query.length === 0) return "none";
  const ranked = neighbours
    .map((n, order) => ({ label: n.label, score: cosine(query, n.vector), order }))
    .sort((a, b) => b.score - a.score || a.order - b.order)
    .slice(0, Math.max(1, k));
  const totals = new Map<SensitiveLabel, number>();
  for (const n of ranked) totals.set(n.label, (totals.get(n.label) ?? 0) + n.score);
  let best: SensitiveLabel = "none";
  let bestScore = -Infinity;
  for (const [label, score] of totals) {
    if (score > bestScore) {
      best = label;
      bestScore = score;
    }
  }
  return best;
}

/* ------------------------------------------------------------ classifier */

export interface Classifier {
  classify(text: string): Promise<SensitiveLabel>;
}

const LABELS: readonly SensitiveLabel[] = [...CATEGORY_NAMES, "none"];

function isLabel(value: string): value is SensitiveLabel {
  return (LABELS as readonly string[]).includes(value);
}

const EXAMPLES = examplesJson as Record<string, string[]>;

export type Ort = typeof import("onnxruntime-web/wasm");

/** Open the classifier at `${base}/model.onnx` + `${base}/tokenizer.json`. */
export async function openClassifier(base: string, ort: Ort, readFile: ModelFileLoader = fetchModelFile): Promise<Classifier> {
  ort.env.wasm.numThreads = 1;
  ort.env.wasm.wasmPaths ??= "/ort/";
  const root = base.replace(/\/+$/, "");
  const [modelBytes, tokenizerBytes] = await Promise.all([
    readFile(`${root}/model.onnx`),
    readFile(`${root}/tokenizer.json`),
  ]);

  const tokenizer = tokenizerFromJson(JSON.parse(new TextDecoder().decode(tokenizerBytes)));
  const session = await ort.InferenceSession.create(modelBytes, { executionProviders: ["wasm"] });

  const run: Run = async (feeds) => {
    const ortFeeds: Record<string, InstanceType<Ort["Tensor"]>> = {};
    for (const [name, tensor] of Object.entries(feeds)) {
      ortFeeds[name] = new ort.Tensor("int64", tensor.data, tensor.dims);
    }
    const result = await session.run(ortFeeds);
    const hidden = result["last_hidden_state"];
    if (hidden === undefined) {
      const first = result[session.outputNames[0] ?? ""];
      if (first === undefined) throw new Error("no last_hidden_state");
      return { last_hidden_state: { data: first.data as Float32Array, dims: [...(first.dims ?? [])] } };
    }
    return { last_hidden_state: { data: hidden.data as Float32Array, dims: [...(hidden.dims ?? [])] } };
  };

  const neighbours: Neighbour[] = [];
  for (const [label, sentences] of Object.entries(EXAMPLES)) {
    if (!isLabel(label)) continue;
    for (const sentence of sentences) {
      if (typeof sentence !== "string") continue;
      neighbours.push({ label, vector: await embed(sentence, tokenizer, run) });
    }
  }

  return {
    async classify(text: string): Promise<SensitiveLabel> {
      const vector = await embed(text, tokenizer, run);
      return knn(vector, neighbours, 3);
    },
  };
}
