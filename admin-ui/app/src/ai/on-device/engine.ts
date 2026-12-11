/* On-device AI on this page: one lazily-loaded Gemma 3 270M session in a
 * worker (worker.ts), shared by every feature; nothing read leaves the
 * device. `onDeviceAi()` is a singleton; a failure marks the device failed
 * for this page, so `route()` falls back to the box. `forget()` stops the
 * worker and drops the cached 330 MB.
 *
 * The model is served at /ai-model/ (modules/on-device-ai.nix); ORT's
 * runtime at /ort/; bytes are cached in the Cache API bucket
 * "losos-ai-model-v1". */

import { deleteCache, type Progress } from "../../voice/files";
import type { DeviceCapability } from "./route";
import type { WorkerId, WorkerIn, WorkerOut } from "./worker";

export type OnDeviceStatus = "idle" | "loading" | "ready" | "failed";

export type Backend = "webgpu" | "wasm";

export interface GenerateRequest {
  /** What the model is told first. */
  system: string;
  /** The person's turn. */
  user: string;
  /** Max new tokens; 256 by default. */
  maxTokens?: number;
  /** Stopping stops generation. */
  signal?: AbortSignal;
  /** Called with each piece of text as it arrives. */
  onText?: (delta: string) => void;
}

export interface OnDeviceAi {
  /** Fetch + warm the model; `progress` gets bytes loaded / total. */
  load(progress?: Progress): Promise<void>;
  /** Answer `user`, streaming pieces to `onText`; resolves with the whole. */
  generate(request: GenerateRequest): Promise<string>;
  readonly status: OnDeviceStatus;
  readonly backend: Backend | null;
  /** Mark this device failed for this page; routing falls back to the box. */
  markFailed(message?: string): void;
  /** Stop the worker, delete the cached model; reset. */
  forget(): Promise<void>;
}

/* The Cache API bucket model bytes are kept in. */
export const AI_CACHE = "losos-ai-model-v1";

function abortError(): Error {
  return new DOMException("stopped", "AbortError");
}

function hasWebGpu(): boolean {
  return typeof navigator !== "undefined" && "gpu" in navigator && (navigator as { gpu?: unknown }).gpu != null;
}

/* What this device can take. */
export function deviceCapability(): DeviceCapability {
  const memory = typeof navigator === "undefined" ? undefined : (navigator as { deviceMemory?: number }).deviceMemory;
  return {
    webgpu: hasWebGpu(),
    memoryGb: typeof memory === "number" && Number.isFinite(memory) ? memory : null,
    failed: failedForPage,
  };
}

let instance: OnDeviceAi | null = null;
let failedForPage = false;

export function onDeviceAi(): OnDeviceAi {
  instance ??= create();
  return instance;
}

function create(): OnDeviceAi {
  let worker: Worker | null = null;
  let status: OnDeviceStatus = "idle";
  let backend: Backend | null = null;
  let ids = 0;
  let loading: Promise<void> | null = null;
  let loadProgress: Progress | undefined;
  let loadResolve: (() => void) | null = null;
  let loadReject: ((e: Error) => void) | null = null;
  const pending = new Map<WorkerId, { resolve: (s: string) => void; reject: (e: Error) => void; onText?: (d: string) => void }>();

  const fail = (message: string): void => {
    status = "failed";
    failedForPage = true;
    backend = null;
    const error = new Error(message);
    const rejectLoad = loadReject;
    loadReject = null;
    loadResolve = null;
    loading = null;
    loadProgress = undefined;
    rejectLoad?.(error);
    for (const p of pending.values()) p.reject(error);
    pending.clear();
    if (worker !== null) {
      worker.terminate();
      worker = null;
    }
  };

  const send = (m: WorkerIn): void => worker?.postMessage(m);

  function ensureWorker(): Worker {
    if (worker !== null) return worker;
    const w = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
    w.onmessage = (ev: MessageEvent<WorkerOut>) => {
      const m = ev.data;
      if (m.type === "progress") {
        loadProgress?.(m.loaded, m.total);
      } else if (m.type === "ready") {
        status = "ready";
        backend = m.backend;
        loading = null;
        loadProgress = undefined;
        const resolve = loadResolve;
        loadResolve = null;
        loadReject = null;
        resolve?.();
      } else if (m.type === "token") {
        pending.get(m.id)?.onText?.(m.text);
      } else if (m.type === "done") {
        const p = pending.get(m.id);
        pending.delete(m.id);
        p?.resolve(m.text);
      } else if (m.type === "error") {
        if (m.id !== undefined) {
          const p = pending.get(m.id);
          pending.delete(m.id);
          p?.reject(new Error(m.message));
          // A run that failed on this device marks it failed for this page.
          failedForPage = true;
          status = "failed";
        } else {
          fail(m.message);
        }
      }
    };
    w.onerror = (ev) => {
      fail(ev.message || "the on-device model worker failed");
    };
    worker = w;
    return w;
  }

  async function load(progress?: Progress): Promise<void> {
    if (status === "ready") return;
    if (failedForPage) throw new Error("on-device AI failed on this page");
    if (loading !== null) return loading;
    status = "loading";
    loadProgress = progress;
    ensureWorker();
    loading = new Promise<void>((resolve, reject) => {
      loadResolve = () => {
        resolve();
      };
      loadReject = reject;
    });
    // Attach a no-op rejection handler; callers handle their own copy.
    void loading.catch(() => undefined);
    send({ type: "load" });
    return loading;
  }

  async function generate(request: GenerateRequest): Promise<string> {
    if (request.signal?.aborted) throw abortError();
    await load();
    if (request.signal?.aborted) throw abortError();
    const id: WorkerId = ids++;
    const { signal, onText } = request;
    return new Promise<string>((resolve, reject) => {
      const onAbort = (): void => {
        send({ type: "cancel", id });
        pending.delete(id);
        reject(abortError());
      };
      pending.set(id, {
        resolve: (s: string) => {
          signal?.removeEventListener("abort", onAbort);
          resolve(s);
        },
        reject: (e: Error) => {
          signal?.removeEventListener("abort", onAbort);
          reject(e);
        },
        onText,
      });
      signal?.addEventListener("abort", onAbort, { once: true });
      send({
        type: "generate",
        id,
        system: request.system,
        user: request.user,
        maxTokens: request.maxTokens ?? 256,
      });
    });
  }

  async function forget(): Promise<void> {
    const w = worker;
    worker = null;
    w?.terminate();
    for (const p of pending.values()) p.reject(new Error("forgotten"));
    pending.clear();
    if (loadReject !== null) {
      const reject = loadReject;
      loadReject = null;
      loadResolve = null;
      reject(new Error("forgotten"));
    }
    loading = null;
    loadProgress = undefined;
    status = "idle";
    backend = null;
    failedForPage = false;
    await deleteCache(AI_CACHE);
  }

  return {
    get status(): OnDeviceStatus {
      return status;
    },
    get backend(): Backend | null {
      return backend;
    },
    load,
    generate,
    markFailed: (message = "on-device AI failed") => fail(message),
    forget,
  };
}
