/* The chat composer fixture, bundled with the app's own plugins and served
 * on loopback under the chat page's policy, for chat-composer.browser.ts. */

import tailwind from "bun-plugin-tailwind";
import { losos } from "../bundler";
import { CHAT_CSP } from "./harness.ts";

const here = import.meta.dir;
const appRoot = `${here}/..`;
const harnessHtml = `${here}/fixtures/chat-composer/index.html`;

const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".ico": "image/x-icon",
  ".wasm": "application/wasm",
  ".woff": "font/woff",
  ".woff2": "font/woff2",
};

// Bun.build makes the folder; Playwright makes the screenshots' one.
const outdir = `${Bun.env.TMPDIR ?? "/tmp"}/chat-composer-${crypto.randomUUID()}`;
const built = await Bun.build({
  entrypoints: [harnessHtml],
  outdir,
  root: appRoot,
  target: "browser",
  plugins: [tailwind, losos({ publicPath: "/", workers: new Map() })],
  define: { "process.env.NODE_ENV": '"development"' },
});
if (!built.success) {
  for (const log of built.logs) console.error(log);
  throw new Error("bundling chat composer harness failed");
}

function csp(body: BodyInit | null, status = 200, contentType = "text/plain; charset=utf-8"): Response {
  return new Response(body, { status, headers: { "Content-Security-Policy": CHAT_CSP, "Content-Type": contentType } });
}
const json = (status: number, body: unknown): Response => csp(JSON.stringify(body), status, "application/json");

function inside(root: string, rel: string): string | null {
  let decoded: string;
  try {
    decoded = decodeURIComponent(rel);
  } catch {
    return null;
  }
  const path = `${root}/${decoded.replace(/^\/+/, "")}`;
  return decoded.split("/").includes("..") ? null : path;
}

/** The file name's extension with its dot, or "" when it has none. */
function extension(path: string): string {
  const name = path.slice(path.lastIndexOf("/") + 1);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot) : "";
}

export const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(req) {
    const pathname = new URL(req.url).pathname;
    if (pathname === "/api/profiles") return json(200, { people: [] });
    if (pathname === "/auth/api/state") return json(200, { status: "OK", data: { username: "matus" } });
    if (pathname.startsWith("/api/")) return json(404, { error: "not found" });
    if (pathname === "/favicon.ico") return csp(null, 204);
    const rel = pathname === "/" ? "tests/fixtures/chat-composer/index.html" : pathname;
    const path = inside(outdir, rel);
    if (path === null) return csp("not found", 404);
    // The typeface is the site's own (fonts.ts), copied beside dist/'s assets.
    const file = Bun.file(pathname.startsWith("/assets/slop-sans-") ? `${appRoot}/dist${pathname}` : path);
    if (!(await file.exists())) return csp("not found", 404);
    return csp(file, 200, TYPES[extension(path)] ?? "application/octet-stream");
  },
});
export const origin = `http://127.0.0.1:${server.port}`;
