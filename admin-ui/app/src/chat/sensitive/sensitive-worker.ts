/// <reference lib="webworker" />
/* The sensitive-topic check, in a worker so typing never stutters:
 * `init` and `classify {id, text}` in, `answer {id, label}` out, the label
 * one of the seven categories or `none`. Nothing leaves the page. */

import { openClassifier, type Classifier } from "./model";
import type { SensitiveIn, SensitiveOut } from "./detector";

const post = (m: SensitiveOut): void => (self as unknown as Worker).postMessage(m);

let ready: Promise<Classifier> | null = null;

function start(): Promise<Classifier> {
  ready ??= (async () => {
    const ort = await import("onnxruntime-web/wasm");
    ort.env.wasm.numThreads = 1;
    ort.env.wasm.proxy = false;
    // The runtime's own files, from the box (build.ts copies them).
    ort.env.wasm.wasmPaths = "/ort/";
    return await openClassifier("/sensitive", ort);
  })();
  ready.catch(() => {
    ready = null;
  });
  return ready;
}

async function classify(id: number, text: string): Promise<void> {
  let label: SensitiveOut["label"] = "none";
  try {
    const classifier = await start();
    label = await classifier.classify(text);
  } catch {
    label = "none"; // the rules still apply; the model is optional
  }
  try {
    post({ type: "answer", id, label });
  } catch {
    // Nothing to do; the page would time out or fall back to rules.
  }
}

let queue: Promise<void> = Promise.resolve();

self.onmessage = (ev: MessageEvent<SensitiveIn>) => {
  const m = ev.data;
  if (m.type === "init") {
    void start().catch(() => undefined);
  } else if (m.type === "classify") {
    queue = queue.then(() => classify(m.id, m.text)).catch(() => undefined);
  }
};
