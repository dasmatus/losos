#!/usr/bin/env python3
"""LosOS ISO Builder GUI — curlable, cross-platform, styled like the LosOS web app.

Builds the LosOS installer ISO and copies it to the user's Downloads folder.

Run locally from the repo:
    python3 tools/iso-builder-gui.py

Curl and run:
    curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/tools/iso-builder-gui.py -o losos-iso-builder.py
    python3 losos-iso-builder.py

Options:
    --repo DIR      Repository root containing flake.nix (default: auto-detect)
    --port PORT     Local server port (default: 8765)
    --no-open       Do not open a browser automatically
    --host HOST     Bind host (default: 127.0.0.1)
"""
from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
import threading
import time
import webbrowser
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse

APP_TITLE = "LosOS ISO Builder"
DEFAULT_PORT = 8765
BUILD_ATTR = ".#nixosConfigurations.iso.config.system.build.isoImage"
BUILD_CMD = ["nix", "build", BUILD_ATTR, "--print-out-paths"]

PAGE_CSS = r"""
/* The web app's own tokens (admin-ui/app/src/styles/tokens.css): light on
 * bare :root, dark when the system asks for it or the page says so. */
:root {
  color-scheme: light dark;
  --ground: #f3f5f7;
  --surface: #ffffff;
  --sunk: #eaedf0;
  --ink: #18212a;
  --muted: #5c6a77;
  --faint: #8c98a4;
  --line: #dce1e6;
  --hair: #eaeef1;
  --accent: #0e6e7d;
  --accent-wash: #e2eff1;
  --ok: #2e7357;
  --warn: #8c6512;
  --crit: #a8443c;
  --elev-card: 0 1px 2px rgb(24 33 42 / 0.05), 0 4px 16px rgb(24 33 42 / 0.06);
  --card-radius: 9px;
  --control-radius: 6px;
  --font-ui: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  --font-code: ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, "Liberation Mono", monospace;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) {
    --ground: #0a0e12;
    --surface: #141b22;
    --sunk: #10171d;
    --ink: #e2e8ee;
    --muted: #94a2b0;
    --faint: #6b7986;
    --line: #212c36;
    --hair: #1a242d;
    --accent: #48b3c0;
    --accent-wash: #0d2a2f;
    --ok: #4fa583;
    --warn: #c79a3e;
    --crit: #d1756c;
    --elev-card: 0 1px 2px rgb(0 0 0 / 0.4);
  }
}
:root[data-theme="dark"] {
  --ground: #0a0e12;
  --surface: #141b22;
  --sunk: #10171d;
  --ink: #e2e8ee;
  --muted: #94a2b0;
  --faint: #6b7986;
  --line: #212c36;
  --hair: #1a242d;
  --accent: #48b3c0;
  --accent-wash: #0d2a2f;
  --ok: #4fa583;
  --warn: #c79a3e;
  --crit: #d1756c;
  --elev-card: 0 1px 2px rgb(0 0 0 / 0.4);
}

* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; }
body {
  margin: 0; background: var(--ground); color: var(--ink);
  font-family: var(--font-ui); font-size: 14px; line-height: 1.45;
  -webkit-font-smoothing: antialiased;
}
code { font-family: var(--font-code); font-size: 0.92em; }
:focus-visible { outline: 2px solid color-mix(in srgb, var(--accent) 60%, transparent); outline-offset: 2px; }

/* The shell on main (components/app-shell.tsx, app-sidebar.tsx): no bar
 * across the top; a sidebar the full height of the window, flush left,
 * with the logo and name at its head. */
body { display: flex; min-height: 100vh; }
.sidebar {
  display: flex; flex-direction: column; flex: none; width: 15rem;
  border-right: 1px solid var(--line); background: color-mix(in srgb, var(--sunk) 90%, transparent);
}
.sidebar-head { display: flex; align-items: center; gap: 8px; padding: 8px 8px 0; min-height: 48px; }
.sidebar img { width: 32px; height: 32px; flex: none; }
.sidebar-name { display: flex; flex-direction: column; min-width: 0; }
.sidebar-title { font-size: 13px; line-height: 1.25; font-weight: 600; color: var(--ink); }
.sidebar-sub { margin-top: 2px; font-size: 11.5px; line-height: 1.25; color: var(--muted); }
.sidebar-foot { margin-top: auto; display: flex; padding: 8px; border-top: 1px solid color-mix(in srgb, var(--line) 70%, transparent); }

.container { flex: 1; min-width: 0; padding: 20px 24px 48px; }
.page { max-width: none; }
.page-title { margin: 0; font-size: 20px; line-height: 1.25; font-weight: 600; letter-spacing: -0.01em; }
.page-desc { margin: 4px 0 0; font-size: 13px; color: var(--muted); }
.stack { display: grid; gap: 24px; margin-top: 24px; }

/* Settings groups and rows (screens/settings/rows.tsx). */
.group-title { margin: 0; padding: 0 6px 6px; font-size: 12.5px; font-weight: 500; color: var(--muted); }
.group {
  overflow: hidden; border-radius: var(--card-radius); border: 1px solid var(--line);
  background: var(--surface); color: var(--ink); box-shadow: var(--elev-card);
}
.row {
  position: relative; display: flex; min-height: 42px; align-items: center; justify-content: space-between;
  gap: 16px; padding: 8px 14px;
}
.row::after {
  content: ""; position: absolute; right: 0; bottom: 0; left: 14px; height: 1px;
  background: var(--hair); pointer-events: none;
}
.row:last-child::after { display: none; }
.row-label { flex: none; font-size: 14px; color: var(--ink); }
.row-value {
  min-width: 0; text-align: right; font-size: 13px; color: var(--muted);
  font-family: var(--font-code); overflow-wrap: anywhere;
}
.row-actions { justify-content: flex-start; gap: 8px; }
/* A long command gets its own full-width line under its label, on one line,
 * cut with an ellipsis when it does not fit; the title shows it whole. */
.row-stack { flex-direction: column; align-items: stretch; gap: 4px; }
.row-code {
  display: block; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}

/* Buttons (components/ui/button.tsx): primary and outline, size md (h-9). */
.btn {
  display: inline-flex; align-items: center; justify-content: center; gap: 8px; height: 36px; padding: 0 16px;
  border-radius: var(--control-radius); border: 1px solid transparent; font: inherit; font-size: 14px;
  font-weight: 500; white-space: nowrap; cursor: pointer; user-select: none;
  transition: background-color 0.15s, border-color 0.15s, color 0.15s, opacity 0.15s;
}
.btn:active:not(:disabled) { transform: scale(0.97); }
.btn:disabled { pointer-events: none; opacity: 0.45; }
.btn-primary { background: var(--accent); color: var(--surface); }
.btn-primary:hover:not(:disabled) { opacity: 0.9; }
.btn-outline { border-color: var(--line); background: var(--surface); color: var(--ink); }
.btn-outline:hover:not(:disabled) { background: var(--sunk); }

/* Status badge (components/ui/badge.tsx). */
.badge {
  display: inline-flex; align-items: center; gap: 6px; border-radius: 999px; padding: 2px 10px;
  font-size: 12px; line-height: 20px; font-weight: 500; white-space: nowrap; background: var(--sunk); color: var(--muted);
}
.badge::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
.badge[data-state="building"] { background: var(--accent-wash); color: var(--accent); }
.badge[data-state="done"] { background: color-mix(in srgb, var(--ok) 12%, transparent); color: var(--ok); }
.badge[data-state="failed"] { background: color-mix(in srgb, var(--crit) 12%, transparent); color: var(--crit); }

/* Status banner. */
.banner {
  border: 1px solid var(--line); border-radius: var(--card-radius); background: var(--surface);
  padding: 12px 14px; font-size: 14px; color: var(--ink);
}
.banner[data-kind="building"] { border-color: color-mix(in srgb, var(--accent) 35%, var(--line)); background: var(--accent-wash); }
.banner[data-kind="done"] { border-color: color-mix(in srgb, var(--ok) 35%, var(--line)); background: color-mix(in srgb, var(--ok) 10%, var(--surface)); }
.banner[data-kind="failed"] { border-color: color-mix(in srgb, var(--crit) 35%, var(--line)); background: color-mix(in srgb, var(--crit) 10%, var(--surface)); }
.indbar { margin-top: 10px; height: 4px; border-radius: 2px; background: var(--sunk); overflow: hidden; display: none; }
.banner[data-kind="building"] .indbar { display: block; }
.indbar span { display: block; width: 30%; height: 100%; border-radius: 2px; background: var(--accent); animation: indslide 1.2s ease-in-out infinite; }
@keyframes indslide { 0% { transform: translateX(-100%); } 50% { transform: translateX(180%); } 100% { transform: translateX(360%); } }

/* Build log: a sunk block in the code font. */
.log {
  margin: 0; padding: 12px 14px; background: var(--sunk); color: var(--ink);
  font-family: var(--font-code); font-size: 12.5px; line-height: 1.55; max-height: 320px; overflow: auto;
  white-space: pre-wrap; word-break: break-word;
}
@media (max-width: 640px) {
  .row { flex-wrap: wrap; }
  .row-value { text-align: left; }
}
"""


def find_repo_root(start: Path) -> Path | None:
    cur = start.resolve()
    for candidate in [cur, *cur.parents]:
        flake = candidate / "flake.nix"
        if flake.is_file():
            try:
                text = flake.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            if "nixosConfigurations" in text and "iso" in text:
                return candidate
    return None


def downloads_dir() -> Path:
    env = os.environ.get("LOSOS_DOWNLOADS_DIR")
    if env:
        return Path(env).expanduser()
    home = Path.home()
    win_profile = os.environ.get("USERPROFILE")
    if platform.system() == "Windows" and win_profile:
        home = Path(win_profile)
    return home / "Downloads"


def find_iso(result_path: Path) -> Path | None:
    candidates: list[Path] = []
    if result_path.is_file() and result_path.suffix.lower() == ".iso":
        candidates.append(result_path)
    if result_path.is_dir():
        candidates.extend(sorted(result_path.glob("iso/*.iso")))
        candidates.extend(sorted(result_path.glob("*.iso")))
    for c in candidates:
        if c.is_file():
            return c.resolve()
    return None


def copy_iso_to_downloads(iso_path: Path, dest_dir: Path) -> Path:
    dest_dir.mkdir(parents=True, exist_ok=True)
    dest = dest_dir / iso_path.name
    if dest.exists():
        stem = dest.stem
        suffix = dest.suffix
        stamp = time.strftime("%Y%m%d-%H%M%S")
        dest = dest_dir / f"{stem}-{stamp}{suffix}"
    shutil.copy2(iso_path, dest)
    return dest


class BuildJob:
    def __init__(self, repo: Path):
        self.repo = repo
        self.lock = threading.Lock()
        self.reset()

    def reset(self) -> None:
        with self.lock:
            self.state = "idle"  # idle|building|done|failed
            self.message = "Ready to build the LosOS ISO."
            self.log_lines: list[str] = []
            self.started_at: float | None = None
            self.finished_at: float | None = None
            self.iso_path: str | None = None
            self.downloads_path: str | None = None
            self.exit_code: int | None = None

    def snapshot(self) -> dict:
        with self.lock:
            return {
                "state": self.state,
                "message": self.message,
                "log": "\n".join(self.log_lines[-400:]),
                "started_at": self.started_at,
                "finished_at": self.finished_at,
                "iso_path": self.iso_path,
                "downloads_path": self.downloads_path,
                "exit_code": self.exit_code,
                "repo": str(self.repo),
                "downloads_dir": str(downloads_dir()),
                "build_cmd": BUILD_CMD,
                "platform": platform.platform(),
            }

    def _append(self, line: str) -> None:
        with self.lock:
            self.log_lines.append(line.rstrip("\n"))
            if len(self.log_lines) > 2000:
                self.log_lines = self.log_lines[-1200:]

    def start(self) -> bool:
        with self.lock:
            if self.state == "building":
                return False
            self.state = "building"
            self.message = "Building ISO… this can take a while."
            self.log_lines = []
            self.started_at = time.time()
            self.finished_at = None
            self.iso_path = None
            self.downloads_path = None
            self.exit_code = None
        t = threading.Thread(target=self._run, daemon=True)
        t.start()
        return True

    def _run(self) -> None:
        repo = self.repo
        env = dict(os.environ)
        cmd = list(BUILD_CMD)
        self._append(f"$ {' '.join(cmd)}")
        self._append(f"repo: {repo}")
        try:
            proc = subprocess.Popen(
                cmd,
                env=env,
                cwd=str(repo),
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
                bufsize=1,
            )
        except Exception as e:  # noqa: BLE001
            with self.lock:
                self.state = "failed"
                self.message = f"Failed to start nix build: {e}"
                self.finished_at = time.time()
                self.exit_code = -1
            self._append(f"error: {e}")
            return

        assert proc.stdout is not None
        out_paths: list[str] = []
        for line in proc.stdout:
            self._append(line)
            s = line.strip()
            if s.startswith("/nix/store/"):
                out_paths.append(s)
        rc = proc.wait()
        with self.lock:
            self.exit_code = rc

        if rc != 0:
            with self.lock:
                self.state = "failed"
                self.message = f"nix build failed (exit {rc})."
                self.finished_at = time.time()
            return

        iso: Path | None = None
        for p in reversed(out_paths):
            iso = find_iso(Path(p))
            if iso:
                break
        if iso is None:
            # fallback: result symlink in repo
            iso = find_iso(repo / "result")
        if iso is None:
            with self.lock:
                self.state = "failed"
                self.message = "Build succeeded but no ISO file was found in the result."
                self.finished_at = time.time()
            return

        try:
            dest = copy_iso_to_downloads(iso, downloads_dir())
        except Exception as e:  # noqa: BLE001
            with self.lock:
                self.state = "failed"
                self.message = f"ISO built but copying to Downloads failed: {e}"
                self.iso_path = str(iso)
                self.finished_at = time.time()
            self._append(f"copy error: {e}")
            return

        with self.lock:
            self.state = "done"
            self.message = f"ISO copied to Downloads: {dest.name}"
            self.iso_path = str(iso)
            self.downloads_path = str(dest)
            self.finished_at = time.time()
        self._append(f"copied: {iso} -> {dest}")


def render_html() -> str:
    css = PAGE_CSS
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{APP_TITLE}</title>
  <style>{css}</style>
</head>
<body>
  <aside class="sidebar" aria-label="LosOS ISO Builder">
    <div class="sidebar-head">
      <img src="data:image/png;base64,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" alt="" width="32" height="32">
      <div class="sidebar-name">
        <span class="sidebar-title">LosOS</span>
        <span class="sidebar-sub">ISO Builder</span>
      </div>
    </div>
    <div class="sidebar-foot">
      <span class="badge" id="badge" data-state="idle">Idle</span>
    </div>
  </aside>
  <main class="container">
   <div class="page">
    <h1 class="page-title" id="build-title">Build installer ISO</h1>
    <p class="page-desc">Builds the installer ISO (<code>{BUILD_ATTR}</code>) with Nix and copies it to your Downloads folder.</p>
    <div class="stack">
      <section aria-labelledby="medium-title">
        <p class="group-title" id="medium-title">Medium</p>
        <div class="group">
          <div class="row"><span class="row-label">Repository</span><span class="row-value" id="repo">-</span></div>
          <div class="row"><span class="row-label">Downloads</span><span class="row-value" id="downloads">-</span></div>
          <div class="row row-stack"><span class="row-label">Build command</span><code class="row-value row-code" id="cmd">-</code></div>
          <div class="row"><span class="row-label">Platform</span><span class="row-value" id="platform">-</span></div>
          <div class="row row-actions">
            <button class="btn btn-primary" id="build-btn" type="button">Build ISO &amp; move to Downloads</button>
            <button class="btn btn-outline" id="refresh-btn" type="button">Refresh</button>
          </div>
        </div>
      </section>

      <div class="banner" id="banner" data-kind="idle" aria-live="polite">
        <span id="banner-msg">Ready.</span>
        <div class="indbar" aria-hidden="true"><span></span></div>
      </div>

      <section aria-labelledby="log-title">
        <p class="group-title" id="log-title">Build log</p>
        <div class="group"><pre class="log" id="log">No build yet.</pre></div>
      </section>

      <section aria-labelledby="result-title">
        <p class="group-title" id="result-title">Result</p>
        <div class="group">
          <div class="row"><span class="row-label">State</span><span class="row-value" id="r-state">idle</span></div>
          <div class="row"><span class="row-label">ISO in store</span><span class="row-value" id="r-iso">-</span></div>
          <div class="row"><span class="row-label">Copied to</span><span class="row-value" id="r-dest">-</span></div>
          <div class="row"><span class="row-label">Exit code</span><span class="row-value" id="r-exit">-</span></div>
        </div>
      </section>
    </div>
   </div>
  </main>
  <script>
    const badge = document.getElementById('badge');
    const banner = document.getElementById('banner');
    const bannerMsg = document.getElementById('banner-msg');
    const logEl = document.getElementById('log');
    const buildBtn = document.getElementById('build-btn');
    const refreshBtn = document.getElementById('refresh-btn');
    function setState(s) {{
      const labels = {{ idle: 'Idle', building: 'Building', done: 'Done', failed: 'Failed' }};
      badge.dataset.state = s.state || 'idle';
      badge.textContent = labels[s.state] || s.state;
      banner.dataset.kind = s.state === 'idle' ? 'idle' : s.state;
      bannerMsg.textContent = s.message || '';
      logEl.textContent = s.log || 'No build yet.';
      document.getElementById('repo').textContent = s.repo || '-';
      document.getElementById('downloads').textContent = s.downloads_dir || '-';
      const cmdEl = document.getElementById('cmd');
      cmdEl.textContent = (s.build_cmd || []).join(' ');
      cmdEl.title = cmdEl.textContent;
      document.getElementById('platform').textContent = s.platform || '-';
      document.getElementById('r-state').textContent = s.state || '-';
      document.getElementById('r-iso').textContent = s.iso_path || '-';
      document.getElementById('r-dest').textContent = s.downloads_path || '-';
      document.getElementById('r-exit').textContent = s.exit_code == null ? '-' : String(s.exit_code);
      buildBtn.disabled = s.state === 'building';
      buildBtn.textContent = s.state === 'building' ? 'Building…' : 'Build ISO & move to Downloads';
    }}
    async function refresh() {{
      try {{
        const r = await fetch('/api/status');
        setState(await r.json());
      }} catch (e) {{
        banner.dataset.kind = 'failed';
        bannerMsg.textContent = 'Cannot reach local app server.';
      }}
    }}
    buildBtn.addEventListener('click', async () => {{
      buildBtn.disabled = true;
      try {{
        const r = await fetch('/api/build', {{ method: 'POST' }});
        setState(await r.json());
      }} catch (e) {{
        banner.dataset.kind = 'failed';
        bannerMsg.textContent = 'Failed to start build.';
      }}
      refresh();
    }});
    refreshBtn.addEventListener('click', refresh);
    refresh();
    setInterval(refresh, 1500);
  </script>
</body>
</html>"""


class Handler(BaseHTTPRequestHandler):
    job: BuildJob

    def log_message(self, fmt: str, *args) -> None:  # quieter
        sys.stderr.write(f"[iso-builder-gui] {self.address_string()} {fmt % args}\n")

    def _send(self, code: int, body: bytes, content_type: str) -> None:
        self.send_response(code)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def _send_json(self, code: int, payload: dict) -> None:
        body = json.dumps(payload).encode("utf-8")
        self._send(code, body, "application/json; charset=utf-8")

    def do_GET(self) -> None:  # noqa: N802
        path = urlparse(self.path).path
        if path == "/" or path == "/index.html":
            self._send(HTTPStatus.OK, render_html().encode("utf-8"), "text/html; charset=utf-8")
            return
        if path == "/api/status":
            self._send_json(HTTPStatus.OK, self.job.snapshot())
            return
        if path == "/api/config":
            self._send_json(HTTPStatus.OK, self.job.snapshot())
            return
        self._send_json(HTTPStatus.NOT_FOUND, {"error": "not found"})

    def do_POST(self) -> None:  # noqa: N802
        path = urlparse(self.path).path
        if path == "/api/build":
            started = self.job.start()
            snap = self.job.snapshot()
            snap["started"] = started
            self._send_json(HTTPStatus.OK, snap)
            return
        self._send_json(HTTPStatus.NOT_FOUND, {"error": "not found"})


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    p = argparse.ArgumentParser(description=APP_TITLE)
    p.add_argument("--repo", default=None, help="Repository root (default: auto-detect)")
    p.add_argument("--port", type=int, default=DEFAULT_PORT, help=f"Local server port (default: {DEFAULT_PORT})")
    p.add_argument("--host", default="127.0.0.1", help="Bind host (default: 127.0.0.1)")
    p.add_argument("--no-open", action="store_true", help="Do not open browser automatically")
    p.add_argument("--smoke", action="store_true", help="Run a smoke check and exit")
    return p.parse_args(argv)


def resolve_repo(arg: str | None) -> Path:
    if arg:
        return Path(arg).expanduser().resolve()
    detected = find_repo_root(Path.cwd())
    if detected:
        return detected
    script_dir = Path(__file__).resolve().parent
    detected = find_repo_root(script_dir)
    if detected:
        return detected
    return Path.cwd().resolve()


def make_server(host: str, port: int, job: BuildJob) -> ThreadingHTTPServer:
    Handler.job = job
    return ThreadingHTTPServer((host, port), Handler)


def smoke_check(repo: Path) -> int:
    job = BuildJob(repo)
    server = make_server("127.0.0.1", 0, job)
    port = server.server_address[1]
    t = threading.Thread(target=server.serve_forever, daemon=True)
    t.start()
    try:
        import urllib.request
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/", timeout=5) as r:
            html = r.read().decode("utf-8")
        required = [
            "--ground", "--accent", "--surface", "LosOS", "Build ISO",
            "btn-primary", "sidebar", "downloads", BUILD_ATTR,
        ]
        missing = [m for m in required if m.lower() not in html.lower()]
        if missing:
            print(f"SMOKE FAIL: missing markers: {missing}")
            return 1
        with urllib.request.urlopen(f"http://127.0.0.1:{port}/api/status", timeout=5) as r:
            status = json.loads(r.read().decode("utf-8"))
        for key in ["state", "repo", "downloads_dir", "build_cmd"]:
            if key not in status:
                print(f"SMOKE FAIL: missing status key {key}")
                return 1
        print("SMOKE OK")
        return 0
    finally:
        server.shutdown()
        server.server_close()


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    repo = resolve_repo(args.repo)
    if args.smoke:
        return smoke_check(repo)

    job = BuildJob(repo)
    if not (repo / "flake.nix").is_file():
        job._append(f"warning: flake.nix not found in {repo}; set --repo to your LosOS checkout")

    server = make_server(args.host, args.port, job)
    url = f"http://{args.host}:{args.port}/"
    print(f"{APP_TITLE} running at {url}")
    print(f"Repo: {repo}")
    print(f"Downloads: {downloads_dir()}")
    print("Press Ctrl+C to stop.")
    if not args.no_open:
        try:
            webbrowser.open(url)
        except Exception:
            pass
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping...")
    finally:
        server.shutdown()
        server.server_close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
