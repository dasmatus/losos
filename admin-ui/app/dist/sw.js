// LosOS web app service worker: keeps the app shell and the fingerprinted
// static assets so the web app keeps working when the box is unreachable,
// in a browser tab, an installed PWA, or the LosOS app's web view.
//
// It stays out of everything else on purpose. Answers from lososd, LosOS
// Cloud's API, LosOS Login and the apps on the box must come from the box,
// not from a copy, and pages the apps serve in subframes are theirs to hand
// out. This worker only takes over top-level documents of the two shells
// and the static files under /assets/.
//
// PRECACHE and VERSION are written by the build (precache.ts): the files the
// admin shell (/) and the LosOS Cloud shell (/cloud/) load before they draw,
// and a hash of them. Lazy chunks are cached when they are first fetched.

const PRECACHE = /* @losos-precache */ ["/assets/index-0decxtbj.js","/assets/index-0kyq7kwz.js","/assets/index-1280tz6w.js","/assets/index-159nkagp.js","/assets/index-2s34vy3z.js","/assets/index-2vzf6v2d.js","/assets/index-3rth41gb.css","/assets/index-45fkq3ty.js","/assets/index-6xkxrz1p.js","/assets/index-7zn2nnvh.js","/assets/index-831z8ve9.js","/assets/index-8g6zpd9c.js","/assets/index-8xf9jmfp.js","/assets/index-9231wfgj.js","/assets/index-amfwb683.js","/assets/index-av4v21yp.js","/assets/index-bv00w3re.js","/assets/index-c46d8npd.js","/assets/index-c8byncxh.js","/assets/index-cfh435s6.js","/assets/index-ee5y68yg.js","/assets/index-ewe45fsm.js","/assets/index-f0a03zzr.js","/assets/index-f3xzzgd9.js","/assets/index-fxeckbm5.js","/assets/index-g06f6ecb.js","/assets/index-gf29kd64.js","/assets/index-gz5bavfe.js","/assets/index-h0bzky4r.js","/assets/index-h6xzzh4r.js","/assets/index-hvrmz1cc.js","/assets/index-m85fbw47.js","/assets/index-pfv4gstz.js","/assets/index-pgts4fzv.js","/assets/index-pppnketb.js","/assets/index-pzmf82w7.js","/assets/index-q0e3zj82.js","/assets/index-swk381eh.js","/assets/index-t04cgjsk.js","/assets/index-tqsxpvgm.js","/assets/index-vbz81vkp.js","/assets/index-xbcjx9f2.js","/assets/index-xd1hrfdz.js","/assets/index-y3pht92r.js","/assets/index-zakqvad2.js","/assets/index-zb6z75tc.css","/assets/index-zz6ptpq1.js","/assets/losos-6c87sm0t.png","/cloud/index.html","/index.html","/manifest.webmanifest","/offline.css","/offline.html","/offline.js","/pwa/apple-touch-icon.png","/pwa/icon-192.png","/pwa/icon-512.png","/pwa/icon-maskable-512.png","/theme-boot.js"];
const VERSION = /* @losos-version */ "de91c3bd1f96744f";

const PREFIX = "losos-shell-";
const CACHE = `${PREFIX}${VERSION}`;
// The cache the worker before this one used (#474).
const LEGACY = "losos-ui-v1";

// Documents that are pages of their own, not the admin or Cloud shell.
const OTHER_PAGES = ["/handbook/", "/basic/", "/chat/", "/manage/", "/kb/", "/wiki/", "/calls/", "/widget-frame/", "/app-frame/", "/auth/"];

const under = (path, prefixes) => prefixes.some((p) => path === p.slice(0, -1) || path.startsWith(p));

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      // One missing file must not fail the whole install: each is added on
      // its own, and a failed one is fetched from the box when needed.
      .then((cache) =>
        Promise.all(
          PRECACHE.map(async (path) => {
            try {
              const res = await fetch(new Request(path, { cache: "reload", credentials: "same-origin" }));
              // Behind LosOS Login a page can be a redirect to sign-in; that
              // is not the shell.
              if (res.ok && !res.redirected) await cache.put(path, res);
            } catch {
              /* fetched from the box when needed */
            }
          }),
        ),
      )
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((k) => (k.startsWith(PREFIX) && k !== CACHE) || k === LEGACY)
            .map((k) => caches.delete(k)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

const isStatic = (path) =>
  path.startsWith("/assets/") ||
  path.startsWith("/pwa/") ||
  path === "/theme-boot.js" ||
  path === "/manifest.webmanifest" ||
  path === "/offline.js" ||
  path === "/offline.css";

function shellFor(path) {
  if (path === "/cloud" || path.startsWith("/cloud/")) return "/cloud/index.html";
  return "/index.html";
}

async function offlineDocument(req, path) {
  const cache = await caches.open(CACHE);
  const exact = await cache.match(req, { ignoreSearch: true });
  if (exact) return exact;
  const shell = await cache.match(shellFor(path));
  if (shell) return shell;
  const offline = await cache.match("/offline.html");
  if (offline) return offline;
  return new Response("Offline", { status: 503, headers: { "Content-Type": "text/plain; charset=utf-8" } });
}

async function navigation(req, path) {
  try {
    const res = await fetch(req);
    // A redirected answer is the sign-in page or another address, and a
    // refused one is not the shell: neither is kept.
    if (res.ok && !res.redirected && (res.headers.get("content-type") || "").includes("text/html")) {
      const copy = res.clone();
      const shell = shellFor(path);
      caches.open(CACHE).then((cache) => cache.put(shell, copy)).catch(() => undefined);
    }
    return res;
  } catch {
    return offlineDocument(req, path);
  }
}

async function staticFile(req) {
  const cache = await caches.open(CACHE);
  const cached = await cache.match(req);
  if (cached) return cached;
  const res = await fetch(req);
  if (res.status === 200 && res.type === "basic") {
    const copy = res.clone();
    cache.put(req, copy).catch(() => undefined);
  }
  return res;
}

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;

  if (req.mode === "navigate" || req.destination === "document") {
    // Subframes (req.destination "iframe") and other apps' pages are left
    // to the browser.
    if (req.destination === "iframe" || under(url.pathname, OTHER_PAGES)) return;
    if (url.pathname.startsWith("/cloud/api/") || url.pathname.startsWith("/api/")) return;
    event.respondWith(navigation(req, url.pathname));
    return;
  }

  if (isStatic(url.pathname)) event.respondWith(staticFile(req));
});

/* Background Sync: edits queued while offline are replayed. Pages holding
 * the outbox are asked to send it; with no page open, this worker replays
 * it itself (same IndexedDB, src/offline/db.ts). */
self.addEventListener("sync", (event) => {
  if (event.tag !== "losos-outbox") return;
  event.waitUntil(relayOutboxSync());
});

async function relayOutboxSync() {
  const clients = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
  if (clients.length > 0) {
    for (const client of clients) client.postMessage({ type: "losos-outbox-replay" });
    return;
  }
  await replayOutboxInWorker();
}

const OFFLINE_DB = "losos-offline";
const OFFLINE_DB_VERSION = 1;
const DOCS_STORE = "docs";
const OUTBOX_STORE = "outbox";

function idb() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(OFFLINE_DB, OFFLINE_DB_VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(DOCS_STORE)) db.createObjectStore(DOCS_STORE, { keyPath: "key" });
      if (!db.objectStoreNames.contains(OUTBOX_STORE)) db.createObjectStore(OUTBOX_STORE, { keyPath: "id" });
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

function readAll(db, store) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(store, "readonly");
    const req = tx.objectStore(store).getAll();
    req.onsuccess = () => resolve(req.result || []);
    req.onerror = () => reject(req.error);
  });
}

function runWrite(db, store, fn) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(store, "readwrite");
    fn(tx.objectStore(store));
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
  });
}

function conflictCopyPath(path, when, variant) {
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

async function putContent(path, content, options) {
  let url = `/cloud/api/files/content?path=${encodeURIComponent(path)}`;
  if (options.ifMatch) url += `&ifMatch=${encodeURIComponent(options.ifMatch)}`;
  if (options.ifNew === true) url += `&ifNew=1`;
  const res = await fetch(url, {
    method: "PUT",
    credentials: "same-origin",
    headers: { "Content-Type": "text/markdown; charset=utf-8" },
    body: content,
  });
  if (!res.ok) throw Object.assign(new Error(res.statusText), { status: res.status });
  try {
    const body = await res.json();
    if (body && typeof body.etag === "string") return body.etag;
    if (body && body.entry && typeof body.entry.etag === "string") return body.entry.etag;
  } catch {
  }
  return "";
}

async function uploadConflictCopy(entry) {
  for (let variant = 1; variant <= 50; variant++) {
    const candidate = conflictCopyPath(entry.path, entry.createdAt, variant);
    try {
      await putContent(candidate, entry.content, { ifNew: true });
      return candidate;
    } catch (err) {
      if (err && (err.status === 412 || err.status === 409)) continue;
      // A conflict reported as 409 by an older box would overwrite nothing;
      // keep the entry for a later replay.
      throw err;
    }
  }
  throw Object.assign(new Error("no free name"), { status: 412 });
}

async function replayOutboxInWorker() {
  let db;
  try {
    db = await idb();
  } catch {
    return;
  }
  let entries;
  try {
    entries = await readAll(db, OUTBOX_STORE);
  } catch {
    return;
  }
  entries.sort((a, b) => (a.createdAt || 0) - (b.createdAt || 0) || String(a.id).localeCompare(String(b.id)));
  for (const entry of entries) {
    try {
      const etag = await putContent(entry.path, entry.content, {
        ifMatch: entry.mode === "create" ? "" : entry.baseEtag || "",
        ifNew: entry.mode === "create",
      });
      await runWrite(db, OUTBOX_STORE, (s) => s.delete(entry.id));
      await runWrite(db, DOCS_STORE, (store) => {
        const req = store.get(entry.key);
        req.onsuccess = () => {
          const cached = req.result;
          if (!cached) return;
          store.put({
            ...cached,
            content: entry.content,
            etag: etag || cached.etag || entry.baseEtag || "",
            dirty: false,
            updatedAt: Date.now(),
          });
        };
      });
    } catch (err) {
      if (err && (err.status === 412 || err.status === 409)) {
        try {
          await uploadConflictCopy(entry);
          await runWrite(db, OUTBOX_STORE, (s) => s.delete(entry.id));
          continue;
        } catch {
          break;
        }
      }
      break;
    }
  }
}

/* Chunks the page loaded before this worker was in control (the lazy route
 * chunks of a first visit). The page sends their paths once it is controlled
 * (src/offline/warm.ts); each is fetched and kept if it is not already. */
self.addEventListener("message", (event) => {
  const data = event.data;
  if (!data || data.type !== "losos-cache-static" || !Array.isArray(data.urls)) return;
  const keep = async () => {
    const cache = await caches.open(CACHE);
    for (const path of data.urls) {
      if (typeof path !== "string") continue;
      let url;
      try {
        url = new URL(path, self.location.origin);
      } catch {
        continue;
      }
      if (url.origin !== self.location.origin || !isStatic(url.pathname)) continue;
      if (await cache.match(url.pathname)) continue;
      try {
        const res = await fetch(url.pathname, { credentials: "same-origin" });
        if (res.status === 200 && res.type === "basic" && !res.redirected) await cache.put(url.pathname, res);
      } catch {
        /* offline: next time */
      }
    }
  };
  event.waitUntil(keep());
});
