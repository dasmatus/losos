/* The model's files, fetched once and kept in the Cache API
 * ("losos-sensitive-v1"), so a second visit downloads nothing. */

/** The Cache Storage name the model files go into. */
enum ModelCache {
  Name = "losos-sensitive-v1",
}

export type Progress = (loaded: number, total: number) => void;

async function cache(): Promise<Cache | null> {
  try {
    return await caches.open(ModelCache.Name);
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

export const fetchModelFile: ModelFileLoader = (url) => fetchBytes(url);
