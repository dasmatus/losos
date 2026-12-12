import { CloudError, contentUrl } from "../cloud/api";
import { getReach, subscribeReach } from "./reachability";
import { remembered } from "./remembered";
import { onForgetOfflineData } from "./wipe";

export const DB_NAME = "losos-offline";
export const DB_VERSION = 1;
export const DOCS_STORE = "docs";
export const OUTBOX_STORE = "outbox";
export const OUTBOX_SYNC_TAG = "losos-outbox";
export const OUTBOX_REPLAY_MESSAGE = "losos-outbox-replay";

export interface OfflineDoc {
  key: string;
  box: string;
  user: string;
  path: string;
  content: string;
  etag: string;
  savedAt: number;
  updatedAt: number;
  dirty: boolean;
}

export type OutboxMode = "update" | "create";

export interface OutboxEntry {
  id: string;
  key: string;
  box: string;
  user: string;
  path: string;
  content: string;
  baseEtag: string;
  mode: OutboxMode;
  createdAt: number;
  updatedAt: number;
  attempts: number;
}

export interface SyncStatus {
  pending: number;
  syncing: boolean;
  conflicts: number;
  conflictPaths: string[];
  lastSyncedAt: number | null;
  lastError: string | null;
}

export interface OfflineScope {
  box: string;
  user: string;
}

export function offlineScope(): OfflineScope {
  let box = "";
  let user = "";
  try {
    if (typeof window !== "undefined") box = window.location.host;
  } catch {
    /* no window */
  }
  try {
    user = remembered()?.user ?? "";
  } catch {
    /* no storage */
  }
  return { box, user };
}

export function docKeyFor(path: string, scope: OfflineScope = offlineScope()): string {
  return `${scope.box}|${scope.user}|${path}`;
}

export function conflictCopyPath(path: string, when: number, variant = 1): string {
  const slash = path.lastIndexOf("/");
  const dir = slash < 0 ? "" : path.slice(0, slash + 1);
  const name = slash < 0 ? path : path.slice(slash + 1);
  const dot = name.lastIndexOf(".");
  const stem = dot <= 0 ? name : name.slice(0, dot);
  const ext = dot <= 0 ? "" : name.slice(dot);
  const date = new Date(when).toISOString().slice(0, 10);
  const infix = variant > 1 ? `offline copy from ${date} ${variant}` : `offline copy from ${date}`;
  return `${dir}${stem} (${infix})${ext}`;
}

const memDocs = new Map<string, OfflineDoc>();
const memOutbox = new Map<string, OutboxEntry>();
let useMemory = typeof indexedDB === "undefined";
let dbPromise: Promise<IDBDatabase> | null = null;

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    let req: IDBOpenDBRequest;
    try {
      req = indexedDB.open(DB_NAME, DB_VERSION);
    } catch (err) {
      reject(err);
      return;
    }
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(DOCS_STORE)) db.createObjectStore(DOCS_STORE, { keyPath: "key" });
      if (!db.objectStoreNames.contains(OUTBOX_STORE)) db.createObjectStore(OUTBOX_STORE, { keyPath: "id" });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

function db(): Promise<IDBDatabase> {
  if (dbPromise === null) {
    dbPromise = openDb().catch((err: unknown) => {
      dbPromise = null;
      useMemory = true;
      throw err;
    });
  }
  return dbPromise;
}

function req<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

function randomId(): string {
  try {
    return crypto.randomUUID();
  } catch {
    return `${Date.now()}-${Math.random().toString(36).slice(2)}`;
  }
}

export async function readDoc(key: string): Promise<OfflineDoc | null> {
  if (useMemory) return memDocs.get(key) ?? null;
  try {
    const conn = await db();
    const tx = conn.transaction(DOCS_STORE, "readonly");
    const found = await req<OfflineDoc | undefined>(tx.objectStore(DOCS_STORE).get(key));
    return found ?? null;
  } catch {
    useMemory = true;
    return memDocs.get(key) ?? null;
  }
}

export async function putDoc(doc: OfflineDoc): Promise<void> {
  memDocs.set(doc.key, { ...doc });
  if (useMemory) return;
  try {
    const conn = await db();
    const tx = conn.transaction(DOCS_STORE, "readwrite");
    await req(tx.objectStore(DOCS_STORE).put(doc));
  } catch {
    useMemory = true;
  }
}

export async function listDocs(): Promise<OfflineDoc[]> {
  if (useMemory) return [...memDocs.values()];
  try {
    const conn = await db();
    const tx = conn.transaction(DOCS_STORE, "readonly");
    return await req<OfflineDoc[]>(tx.objectStore(DOCS_STORE).getAll());
  } catch {
    useMemory = true;
    return [...memDocs.values()];
  }
}

export async function cacheDoc(path: string, content: string, etag: string, key = docKeyFor(path)): Promise<void> {
  const scope = offlineScope();
  const before = await readDoc(key);
  const now = Date.now();
  await putDoc({
    key,
    box: before?.box ?? scope.box,
    user: before?.user ?? scope.user,
    path,
    content,
    etag,
    savedAt: before?.savedAt ?? now,
    updatedAt: now,
    dirty: false,
  });
}

export async function listOutbox(): Promise<OutboxEntry[]> {
  let list: OutboxEntry[];
  if (useMemory) {
    list = [...memOutbox.values()];
  } else {
    try {
      const conn = await db();
      const tx = conn.transaction(OUTBOX_STORE, "readonly");
      list = await req<OutboxEntry[]>(tx.objectStore(OUTBOX_STORE).getAll());
    } catch {
      useMemory = true;
      list = [...memOutbox.values()];
    }
  }
  return list.sort((a, b) => a.createdAt - b.createdAt || a.id.localeCompare(b.id));
}

async function getOutbox(id: string): Promise<OutboxEntry | null> {
  if (useMemory) return memOutbox.get(id) ?? null;
  try {
    const conn = await db();
    const tx = conn.transaction(OUTBOX_STORE, "readonly");
    const found = await req<OutboxEntry | undefined>(tx.objectStore(OUTBOX_STORE).get(id));
    return found ?? null;
  } catch {
    useMemory = true;
    return memOutbox.get(id) ?? null;
  }
}

export async function getPendingForKey(key: string): Promise<OutboxEntry | null> {
  const list = await listOutbox();
  return list.find((e) => e.key === key) ?? null;
}

export async function queueOutbox(input: {
  key?: string;
  path: string;
  content: string;
  baseEtag?: string;
  mode?: OutboxMode;
  createdAt?: number;
}): Promise<OutboxEntry> {
  const scope = offlineScope();
  const key = input.key ?? docKeyFor(input.path, scope);
  const now = Date.now();
  const list = await listOutbox();
  const existing = list.find((e) => e.key === key) ?? null;
  const entry: OutboxEntry = {
    id: existing?.id ?? randomId(),
    key,
    box: existing?.box ?? scope.box,
    user: existing?.user ?? scope.user,
    path: input.path,
    content: input.content,
    baseEtag: existing?.baseEtag ?? input.baseEtag ?? "",
    mode: existing?.mode === "create" ? "create" : (input.mode ?? "update"),
    createdAt: existing?.createdAt ?? input.createdAt ?? now,
    updatedAt: now,
    attempts: existing?.attempts ?? 0,
  };
  memOutbox.set(entry.id, { ...entry });
  if (!useMemory) {
    try {
      const conn = await db();
      const tx = conn.transaction(OUTBOX_STORE, "readwrite");
      await req(tx.objectStore(OUTBOX_STORE).put(entry));
    } catch {
      useMemory = true;
    }
  }
  await refreshPending();
  return entry;
}

export async function removeOutbox(id: string): Promise<void> {
  memOutbox.delete(id);
  if (!useMemory) {
    try {
      const conn = await db();
      const tx = conn.transaction(OUTBOX_STORE, "readwrite");
      await req(tx.objectStore(OUTBOX_STORE).delete(id));
    } catch {
      useMemory = true;
    }
  }
  await refreshPending();
}

let offlineEditChain: Promise<void> = Promise.resolve();

export function queueOfflineEdit(input: {
  key: string;
  path: string;
  content: string;
  baseEtag: string;
  mode: OutboxMode;
}): Promise<void> {
  const run = offlineEditChain.then(() => queueOfflineEditOnce(input));
  offlineEditChain = run.catch(() => undefined);
  return run;
}

async function queueOfflineEditOnce(input: {
  key: string;
  path: string;
  content: string;
  baseEtag: string;
  mode: OutboxMode;
}): Promise<void> {
  const scope = offlineScope();
  const cached = await readDoc(input.key);
  await queueOutbox({
    key: input.key,
    path: input.path,
    content: input.content,
    baseEtag: input.baseEtag,
    mode: input.mode,
  });
  const now = Date.now();
  await putDoc({
    key: input.key,
    box: cached?.box ?? scope.box,
    user: cached?.user ?? scope.user,
    path: input.path,
    content: input.content,
    etag: cached?.etag ?? input.baseEtag,
    savedAt: cached?.savedAt ?? now,
    updatedAt: now,
    dirty: true,
  });
  void requestBackgroundSync();
}

export async function clearOfflineData(): Promise<void> {
  memDocs.clear();
  memOutbox.clear();
  if (!useMemory) {
    try {
      const conn = await db();
      const tx = conn.transaction([DOCS_STORE, OUTBOX_STORE], "readwrite");
      const done = new Promise<void>((resolve, reject) => {
        tx.oncomplete = () => resolve();
        tx.onerror = () => reject(tx.error);
        tx.onabort = () => reject(tx.error);
      });
      tx.objectStore(DOCS_STORE).clear();
      tx.objectStore(OUTBOX_STORE).clear();
      await done;
    } catch {
      useMemory = true;
    }
  }
  setSync({
    pending: 0,
    syncing: false,
    conflicts: 0,
    conflictPaths: [],
    lastSyncedAt: null,
    lastError: null,
  });
}

/* ── Sync status ─────────────────────────────────────────────────────────── */

let syncStatus: SyncStatus = {
  pending: 0,
  syncing: false,
  conflicts: 0,
  conflictPaths: [],
  lastSyncedAt: null,
  lastError: null,
};
const listeners = new Set<() => void>();

export function getSyncStatus(): SyncStatus {
  return syncStatus;
}

export function subscribeSyncStatus(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function setSync(patch: Partial<SyncStatus>): void {
  syncStatus = { ...syncStatus, ...patch };
  for (const fn of listeners) fn();
}

async function refreshPending(): Promise<void> {
  const list = await listOutbox();
  setSync({ pending: list.length });
}

export function clearSyncConflicts(): void {
  setSync({ conflicts: 0, conflictPaths: [] });
}

/* ── Replay ──────────────────────────────────────────────────────────────── */

export function isNetworkError(err: unknown): boolean {
  if (err instanceof CloudError) return err.status === 0 || err.code === "network";
  if (err instanceof DOMException && err.name === "AbortError") return false;
  return true;
}

export async function remotePut(
  path: string,
  content: string,
  options: { ifMatch?: string; ifNew?: boolean } = {},
): Promise<string | null> {
  let url = contentUrl(path);
  if (options.ifMatch !== undefined && options.ifMatch !== "") url += `&ifMatch=${encodeURIComponent(options.ifMatch)}`;
  if (options.ifNew === true) url += "&ifNew=1";
  const res = await fetch(url, {
    method: "PUT",
    credentials: "same-origin",
    headers: { "Content-Type": "text/markdown; charset=utf-8" },
    body: content,
  });
  if (res.status === 401) throw new CloudError(401, "signIn", "signed out");
  if (!res.ok) {
    let code = "internal";
    try {
      code = ((await res.json()) as { code?: string }).code ?? code;
    } catch {
      /* not JSON */
    }
    throw new CloudError(res.status, code, res.statusText);
  }
  try {
    const body = (await res.json()) as { etag?: string; entry?: { etag?: string } } | null;
    if (typeof body?.etag === "string") return body.etag;
    if (typeof body?.entry?.etag === "string") return body.entry.etag;
    return null;
  } catch {
    return null;
  }
}

async function uploadConflictCopy(entry: OutboxEntry): Promise<string> {
  for (let variant = 1; variant <= 50; variant++) {
    const candidate = conflictCopyPath(entry.path, entry.createdAt, variant);
    try {
      await remotePut(candidate, entry.content, { ifNew: true });
      return candidate;
    } catch (err) {
      if (err instanceof CloudError && err.status === 412) continue;
      throw err;
    }
  }
  throw new CloudError(412, "exists", "no free name for an offline copy");
}

let replaying: Promise<void> | null = null;

export function replayOutbox(): Promise<void> {
  replaying ??= runReplay().finally(() => {
    replaying = null;
  });
  return replaying;
}

async function runReplay(): Promise<void> {
  if (typeof navigator !== "undefined" && navigator.onLine === false) return;
  let entries: OutboxEntry[] = [];
  try {
    entries = await listOutbox();
  } catch {
    return;
  }
  await refreshPending();
  if (entries.length === 0) return;
  setSync({ syncing: true, lastError: null });
  let failure: string | null = null;
  try {
    for (const queued of entries) {
      const current = await getOutbox(queued.id);
      if (current === null) continue;
      try {
        const etag = await remotePut(
          current.path,
          current.content,
          current.mode === "create"
            ? { ifNew: true }
            : current.baseEtag !== ""
              ? { ifMatch: current.baseEtag }
              : {},
        );
        await removeOutbox(current.id);
        const cached = await readDoc(current.key);
        const now = Date.now();
        await putDoc({
          key: current.key,
          box: current.box,
          user: current.user,
          path: current.path,
          content: current.content,
          etag: etag ?? cached?.etag ?? current.baseEtag,
          savedAt: cached?.savedAt ?? now,
          updatedAt: now,
          dirty: false,
        });
      } catch (err) {
        if (isNetworkError(err)) {
          failure = "network";
          break;
        }
        if (err instanceof CloudError && err.status === 412) {
          try {
            const copyPath = await uploadConflictCopy(current);
            await removeOutbox(current.id);
            const cached = await readDoc(current.key);
            if (cached !== null) await putDoc({ ...cached, dirty: false, updatedAt: Date.now() });
            setSync({
              conflicts: syncStatus.conflicts + 1,
              conflictPaths: [...syncStatus.conflictPaths, copyPath],
            });
            continue;
          } catch (copyErr) {
            if (isNetworkError(copyErr)) {
              failure = "network";
              break;
            }
            failure = "copy";
            break;
          }
        }
        if (err instanceof CloudError && err.status === 401) {
          failure = "signedOut";
          break;
        }
        failure = "server";
        break;
      }
    }
  } finally {
    setSync({ syncing: false, lastError: failure });
    if (failure === null) setSync({ lastSyncedAt: Date.now() });
    await refreshPending();
  }
}

/* ── Background Sync ─────────────────────────────────────────────────────── */

export async function requestBackgroundSync(): Promise<boolean> {
  try {
    if (typeof navigator === "undefined" || !("serviceWorker" in navigator)) return false;
    const reg = await navigator.serviceWorker.ready;
    const sync = (reg as ServiceWorkerRegistration & { sync?: { register(tag: string): Promise<void> } }).sync;
    if (sync === undefined) return false;
    await sync.register(OUTBOX_SYNC_TAG);
    return true;
  } catch {
    return false;
  }
}

let started = false;

export function startOfflineSync(): void {
  if (started || typeof window === "undefined") return;
  started = true;
  window.addEventListener("online", () => void replayOutbox());
  window.addEventListener("online", () => void requestBackgroundSync());
  subscribeReach(() => {
    if (getReach() === "online") void replayOutbox();
  });
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") void replayOutbox();
  });
  if (typeof navigator !== "undefined" && "serviceWorker" in navigator) {
    navigator.serviceWorker.addEventListener("message", (event: MessageEvent) => {
      const data = event.data as { type?: string } | null;
      if (data?.type === OUTBOX_REPLAY_MESSAGE) void replayOutbox();
    });
  }
  void replayOutbox();
}

export async function forgetOfflineDocuments(): Promise<void> {
  await clearOfflineData();
}

onForgetOfflineData(forgetOfflineDocuments);
