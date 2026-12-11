/// <reference lib="webworker" />
/* On-device AI runs here: Gemma 3 270M (nix/on-device-ai.nix serves it at
 * /ai-model/) on ONNX Runtime in WebAssembly, or WebGPU when the device
 * has it, in a worker of its own so a question asked never holds up the
 * page. Nothing read leaves this page.
 *
 *   in : {type:"load"}
 *   out: {type:"progress", loaded, total} ...
 *        {type:"ready", backend:"webgpu"|"wasm"}
 *   in : {type:"generate", id, system, user, maxTokens}
 *   out: {type:"token", id, text} ... {type:"done", id, text}
 *   in : {type:"cancel", id}
 *   out: {type:"error", id?, message}
 */

import type { InferenceSession } from "onnxruntime-web/wasm";
import { fetchBytes } from "../../voice/files";
import { type Ort, generate } from "./generate";
import { gemmaPrompt } from "./prompt";
import { GemmaTokenizer } from "./tokenizer";

export type WorkerId = number | string;

export type WorkerIn =
  | { type: "load" }
  | { type: "generate"; id: WorkerId; system?: string; user: string; maxTokens?: number }
  | { type: "cancel"; id: WorkerId };

export type WorkerOut =
  | { type: "progress"; loaded: number; total: number }
  | { type: "ready"; backend: "webgpu" | "wasm" }
  /* One piece of text `id`; `done` closes it with the whole answer. */
  | { type: "token"; id: WorkerId; text: string }
  | { type: "done"; id: WorkerId; text: string }
  | { type: "error"; id?: WorkerId; message: string };

const post = (m: WorkerOut): void => (self as unknown as Worker).postMessage(m);

const BASE = `${(import.meta.env?.BASE_URL ?? "/")}`;
const MODEL_URL = `${BASE}ai-model/model.onnx`;
const MODEL_DATA_URL = `${BASE}ai-model/model.onnx_data`;
const TOKENIZER_URL = `${BASE}ai-model/tokenizer.json`;

/* The model's external weights name inside model.onnx. */
const EXTERNAL_DATA_NAME = "model_q4.onnx_data";

/* What the Nix package ships, for progress before Content-Length arrives. */
const SIZES = [242_522, 322_933_248, 20_323_013];
const TOTAL = SIZES.reduce((a, b) => a + b, 0);

const CACHE = "losos-ai-model-v1";

let session: InferenceSession | null = null;
let tok: GemmaTokenizer | null = null;
let backend: "webgpu" | "wasm" = "wasm";
let ort: Ort | null = null;

let loading: Promise<void> | null = null;

const cancelled = new Set<WorkerId>();
/* Generation runs one request at a time, in the order asked. */
let queue: Promise<void> = Promise.resolve();

function ortWasm(runtime: Ort): void {
  runtime.env.wasm.wasmPaths = "/ort/";
  // This runs in a worker already; a thread pool needs the page to be
  // cross-origin isolated (modules/containers.nix sends the headers).
  runtime.env.wasm.proxy = false;
  runtime.env.wasm.numThreads = self.crossOriginIsolated
    ? Math.min(4, Math.max(1, (navigator.hardwareConcurrency ?? 1) - 1))
    : 1;
}

function hasWebGpu(): boolean {
  return typeof navigator !== "undefined" && "gpu" in navigator && (navigator as { gpu?: unknown }).gpu != null;
}

async function open(): Promise<void> {
  /* Bytes fetched once, cached in the Cache API under this model's own
   * bucket; `loaded`/`total` across the three files together. */
  const loadedBytes = [0, 0, 0];
  const totals = [...SIZES];
  const report =
    (which: number, knownTotal: number) =>
    (loaded: number, total: number): void => {
      loadedBytes[which] = loaded;
      totals[which] = total > 0 ? total : knownTotal;
      let loadedSum = 0;
      let totalSum = 0;
      for (const [i, v] of loadedBytes.entries()) {
        loadedSum += v;
        totalSum += totals[i] ?? knownTotal;
      }
      post({ type: "progress", loaded: loadedSum, total: totalSum || TOTAL });
    };

  const modelBytes = await fetchBytes(MODEL_URL, report(0, SIZES[0]!), CACHE);
  const dataBytes = await fetchBytes(MODEL_DATA_URL, report(1, SIZES[1]!), CACHE);
  const tokenizerBytes = await fetchBytes(TOKENIZER_URL, report(2, SIZES[2]!), CACHE);
  tok = GemmaTokenizer.fromJson(JSON.parse(new TextDecoder().decode(tokenizerBytes)));

  const tryBackend = async (which: "webgpu" | "wasm"): Promise<void> => {
    const module = which === "webgpu" ? await import("onnxruntime-web/webgpu") : await import("onnxruntime-web/wasm");
    const runtime = module as unknown as Ort;
    ortWasm(runtime);
    session = await runtime.InferenceSession.create(modelBytes, {
      executionProviders: [which === "webgpu" ? "webgpu" : "wasm"],
      externalData: [{ path: EXTERNAL_DATA_NAME, data: dataBytes }],
    });
    ort = runtime;
    backend = which;
  };

  if (hasWebGpu()) {
    try {
      await tryBackend("webgpu");
      post({ type: "ready", backend: "webgpu" });
      return;
    } catch {
      // Any failure: WASM runs everywhere, just slower.
      session = null;
    }
  }
  await tryBackend("wasm");
  post({ type: "ready", backend: "wasm" });
}

async function run(m: Extract<WorkerIn, { type: "generate" }>): Promise<void> {
  const id = m.id;
  try {
    if (session === null || tok === null || ort === null) throw new Error("the model is not loaded");
    if (cancelled.has(id)) return;
    const prompt = gemmaPrompt(tok, { system: m.system, user: m.user });
    const stream = tok.streaming();
    let text = "";
    await generate(ort, session, {
      prompt,
      maxTokens: m.maxTokens ?? 256,
      shouldCancel: () => cancelled.has(id),
      onToken: (token) => {
        if (cancelled.has(id)) return;
        const piece = stream.push([token]);
        if (piece !== "") {
          text += piece;
          post({ type: "token", id, text: piece });
        }
      },
    });
    const tail = cancelled.has(id) ? "" : stream.flush();
    if (tail !== "") {
      text += tail;
      post({ type: "token", id, text: tail });
    }
    post({ type: "done", id, text });
  } catch (e) {
    post({ type: "error", id, message: e instanceof Error ? e.message : String(e) });
  } finally {
    cancelled.delete(id);
  }
}

self.onmessage = (ev: MessageEvent<WorkerIn>) => {
  const m = ev.data;
  if (m.type === "load") {
    if (loading === null) {
      loading = open().catch((e: unknown) => {
        loading = null;
        post({ type: "error", message: e instanceof Error ? e.message : String(e) });
      });
    }
  } else if (m.type === "generate") {
    queue = queue.then(() => run(m));
  } else {
    cancelled.add(m.id);
  }
};

/* Which backend was chosen, for diagnostics. */
export function chosenBackend(): "webgpu" | "wasm" {
  return backend;
}
