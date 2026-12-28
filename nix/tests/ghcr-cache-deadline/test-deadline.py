#!/usr/bin/env python3
"""Stand-alone check of the deadline and cooldown in losos-ghcr-cache.

Runs the proxy's fetch_artifact against a stub registry whose manifest
resolves, and a stub `aria2c` that wedges like the real downloader did on
the edge LAN (never exits). The deadline must fire, the fetch must answer
False, and after the limit is reached further fetches must refuse without
touching the downloader.

    PATH=<this dir>:$PATH python3 test-deadline.py
"""
import http.server
import importlib.util
import json
import os
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
HASH = "0" * 32


class Registry(http.server.BaseHTTPRequestHandler):
    """Token + manifest endpoints; the blob is never reached (aria2c wedges)."""

    def log_message(self, *args):
        pass

    def _send(self, status, body, extra=None):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        for name, value in (extra or {}).items():
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        if path == "/token":
            return self._send(200, {"token": "stub-token"})
        if path.endswith(f"/manifests/{HASH}"):
            if self.headers.get("Authorization") != "Bearer stub-token":
                realm = f"http://127.0.0.1:{self.server.server_address[1]}/token"
                challenge = f'Bearer realm="{realm}",service="stub",scope="repository:dasmatus/losos/nix-cache:pull"'
                return self._send(401, "unauthorized", {"WWW-Authenticate": challenge})
            manifest = {"layers": [{"digest": "sha256:" + "aa" * 32,
                                     "mediaType": "application/x-nix-narinfo",
                                     "annotations": {"org.opencontainers.image.title": HASH + ".narinfo"}}]}
            return self._send(200, manifest)
        return self._send(404, "not found")


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Registry)
threading.Thread(target=server.serve_forever, daemon=True).start()

os.environ["LOSOS_GHCR_CACHE_PULL_TIMEOUT"] = "2"
os.environ["LOSOS_GHCR_CACHE_DIR"] = os.path.join(HERE, "cache")
os.environ["LOSOS_GHCR_CACHE_REGISTRY_URL"] = f"http://127.0.0.1:{server.server_address[1]}"
if HERE not in os.environ.get("PATH", ""):
    os.environ["PATH"] = HERE + ":" + os.environ.get("PATH", "")

spec = importlib.util.spec_from_file_location(
    "ghcr", os.path.join(HERE, "..", "..", "..", "tools", "losos-ghcr-cache.py"))
ghcr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ghcr)

times = []
for _ in range(ghcr.FAILURE_LIMIT):
    t0 = time.time()
    assert ghcr.fetch_artifact(HASH) is False
    times.append(time.time() - t0)
    assert times[-1] < 10, f"the deadline did not fire: {times[-1]:.1f}s"

# The limit is reached: the next fetch refuses without spawning the stub.
t0 = time.time()
assert ghcr.fetch_artifact(HASH) is False
assert time.time() - t0 < 1, "the cooldown did not refuse instantly"

print("deadline and cooldown behave: "
      + ", ".join(f"{t:.1f}s" for t in times)
      + ", then instant refusal")
