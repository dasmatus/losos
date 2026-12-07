// LosOS web app service worker: keeps the app shell and the fingerprinted
// static assets so the web app keeps working when the box is unreachable,
// in a browser tab, an installed PWA, or the Tauri app's web view.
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

const PRECACHE = /* @losos-precache */ ["/index.html", "/cloud/index.html", "/theme-boot.js"];
const VERSION = /* @losos-version */ "dev";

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
