#!/usr/bin/env python3
"""Small on-demand Nix cache backed by the public GHCR OCI artifacts.

One signed narinfo/NAR pair per store hash at nix-cache:<store-hash>; Nix
talks HTTP, aria2c pulls on demand, and only the unsigned URL field is rewritten.
"""
import http.server
import os
import re
import shutil
import socket
import sys
import tempfile
import threading
import time
from pathlib import Path
from urllib.parse import urlsplit

# Beside this file in every layout (checkout, dev shell, packaged pair).
sys.path.insert(0, str(Path(__file__).resolve().parent))
import ghcr_pull

def _load_config():
    """All settings, grouped by subsystem; the environment is queried here, once."""
    env = os.environ
    def text(name, default): return env.get(name) or default
    def num(name, default): return int(text(name, str(default)))
    return {
        "listen": {"host": text("LOSOS_GHCR_CACHE_HOST", "127.0.0.1"), "port": num("LOSOS_GHCR_CACHE_PORT", 8787),
                   "listen_fds": num("LISTEN_FDS", 0), "listen_pid": num("LISTEN_PID", 0),
                   "server_version": text("LOSOS_GHCR_CACHE_SERVER_VERSION", "LosOS-GHCR-Cache/1")},
        "upstream": {"repository": text("LOSOS_GHCR_CACHE", "ghcr.io/dasmatus/losos/nix-cache"),
                     "aria2c": text("LOSOS_GHCR_CACHE_ARIA2C", "aria2c"), "pull_timeout": num("LOSOS_GHCR_CACHE_PULL_TIMEOUT", 600),
                     "registry_url": text("LOSOS_GHCR_CACHE_REGISTRY_URL", "")},
        # Behind the box's local copy, storage only bridges narinfo->NAR; unset (installer, CI), artifacts are kept.
        "storage": {"cache": Path(text("LOSOS_GHCR_CACHE_DIR", "/var/cache/losos-ghcr-cache")),
                    "keep_seconds": num("LOSOS_GHCR_CACHE_KEEP_SECONDS", 0)},
        # After failure_limit failed pulls a path answers 404 for the cooldown, instead of stalling installs.
        "protection": {"failure_limit": num("LOSOS_GHCR_CACHE_FAILURE_LIMIT", 3),
                       "cooldown_seconds": num("LOSOS_GHCR_CACHE_COOLDOWN", 600), "max_pulls": num("LOSOS_GHCR_CACHE_MAX_PULLS", 4)},
        "cache_info": {"store_dir": text("LOSOS_GHCR_CACHE_STORE_DIR", "/nix/store"),
                       "priority": text("LOSOS_GHCR_CACHE_PRIORITY", "25"), "want_mass_query": text("LOSOS_GHCR_CACHE_WANT_MASS_QUERY", "1")},
    }


# Cached result of the one environment query below; later os.environ changes do not affect a running proxy.
CONFIG = _load_config()
CACHE = CONFIG["storage"]["cache"]
KEEP_SECONDS = CONFIG["storage"]["keep_seconds"]
PULL_TIMEOUT = CONFIG["upstream"]["pull_timeout"]
FAILURE_LIMIT = CONFIG["protection"]["failure_limit"]
COOLDOWN_SECONDS = CONFIG["protection"]["cooldown_seconds"]
threading.stack_size(256 * 1024)  # burst threads on small hosts (0.1 CPU/512MB): default 8MB stacks add up
PULL_SLOTS = threading.BoundedSemaphore(CONFIG["protection"]["max_pulls"])
STORE_HASH = re.compile(r"^[0-9a-df-np-sv-z]{32}$")
NAR_NAME = re.compile(r"^[0-9a-df-np-sv-z]{1,64}\.nar(?:\.(?:zst|xz|bz2))?$")
locks = {}
locks_guard = threading.Lock()
failures = {}
failures_guard = threading.Lock()

def cached_nar(hash_value):
    directory = CACHE / "nar" / hash_value
    if not directory.is_dir():
        return None
    files = [p for p in directory.iterdir() if p.is_file() and NAR_NAME.fullmatch(p.name)]
    return files[0] if len(files) == 1 else None


def sweep():
    """Drop artifacts pulled more than KEEP_SECONDS ago."""
    if KEEP_SECONDS <= 0 or not CACHE.is_dir():
        return
    cutoff = time.time() - KEEP_SECONDS
    for info in CACHE.glob("*.narinfo"):
        try:
            if info.stat().st_mtime < cutoff:
                info.unlink()
        except FileNotFoundError:
            pass
    nar_root = CACHE / "nar"
    if nar_root.is_dir():
        for directory in nar_root.iterdir():
            try:
                if directory.is_dir() and directory.stat().st_mtime < cutoff:
                    shutil.rmtree(directory, ignore_errors=True)
            except FileNotFoundError:
                pass


def record_failure(hash_value):
    with failures_guard:
        strikes, _ = failures.get(hash_value, (0, 0))
        failures[hash_value] = (strikes + 1, time.time())


def clear_failures(hash_value):
    with failures_guard:
        failures.pop(hash_value, None)


def fetch_artifact(hash_value):
    sweep()
    info = CACHE / (hash_value + ".narinfo")
    if info.is_file() and cached_nar(hash_value):
        return True
    with locks_guard:
        path_lock = locks.setdefault(hash_value, threading.Lock())
    with path_lock:
        if info.is_file() and cached_nar(hash_value):
            return True
        with failures_guard:
            strikes, since = failures.get(hash_value, (0, 0))
            if strikes >= FAILURE_LIMIT and time.time() - since < COOLDOWN_SECONDS:
                # Within the cooldown: refuse without network, so Nix fails fast instead of waiting on a wedged pull.
                return False
            if strikes >= FAILURE_LIMIT:
                # Cooldown expired: one fresh attempt; others wait on the lock.
                failures[hash_value] = (strikes, time.time())
        # Saturated (small host, burst): answer a miss now instead of piling up aria2c processes.
        if not PULL_SLOTS.acquire(timeout=120): return False
        try:
            CACHE.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(prefix="losos-ghcr-", dir=CACHE) as temporary:
                upstream = CONFIG["upstream"]
                pulled = ghcr_pull.pull(upstream["repository"], hash_value, Path(temporary),
                                        upstream["aria2c"], PULL_TIMEOUT, upstream["registry_url"])
                if not pulled:
                    record_failure(hash_value)
                    return False
                root = Path(temporary)
                narinfos = list(root.glob("*.narinfo"))
                if len(narinfos) != 1 or narinfos[0].name != info.name:
                    return False
                lines = narinfos[0].read_text(encoding="utf-8").splitlines()
                urls = [line[5:].strip() for line in lines if line.startswith("URL: ")]
                if len(urls) != 1:
                    return False
                nar_name = Path(urlsplit(urls[0]).path).name
                if not NAR_NAME.fullmatch(nar_name):
                    return False
                nar_source = root / nar_name
                if not nar_source.is_file():
                    return False
                nar_root = (CACHE / "nar").resolve()
                destination = (nar_root / hash_value).resolve()
                try:
                    destination.relative_to(nar_root)
                except ValueError:
                    return False
                destination.mkdir(parents=True, exist_ok=True)
                nar_target = destination / nar_name
                nar_target_resolved = nar_target.resolve()
                try:
                    nar_target_resolved.relative_to(destination)
                except ValueError:
                    return False
                os.replace(nar_source, nar_target_resolved)
                rewritten = []
                for line in lines:
                    rewritten.append(f"URL: nar/{hash_value}/{nar_name}" if line.startswith("URL: ") else line)
                temporary_info = CACHE / (hash_value + ".narinfo.tmp")
                temporary_info.write_text("\n".join(rewritten) + "\n", encoding="utf-8")
                os.replace(temporary_info, info)
                clear_failures(hash_value)
                return True
        finally: PULL_SLOTS.release()

class Handler(http.server.BaseHTTPRequestHandler):
    server_version = CONFIG["listen"]["server_version"]

    def log_message(self, fmt, *args):
        print("losos-ghcr-cache:", fmt % args, flush=True)

    def respond(self, status, body, content_type="text/plain; charset=utf-8"):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def respond_file(self, path):
        size = path.stat().st_size
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(size))
        self.end_headers()
        if self.command != "HEAD":
            with path.open("rb") as source:
                shutil.copyfileobj(source, self.wfile, length=256 * 1024)

    def do_HEAD(self):
        self.do_GET()

    def do_GET(self):
        path = urlsplit(self.path).path.lstrip("/")
        if path == "nix-cache-info":
            info = CONFIG["cache_info"]
            return self.respond(200, f"StoreDir: {info['store_dir']}\nWantMassQuery: {info['want_mass_query']}\nPriority: {info['priority']}\n".encode(),
                                "text/x-nix-cache-info")
        if path.endswith(".narinfo"):
            hash_value = path[:-8]
            if not STORE_HASH.fullmatch(hash_value) or "/" in path:
                return self.respond(404, b"not found\n")
            if not fetch_artifact(hash_value):
                return self.respond(404, b"cache miss\n")
            return self.respond(200, (CACHE / (hash_value + ".narinfo")).read_bytes(),
                                "text/x-nix-narinfo")
        parts = path.split("/")
        if len(parts) == 3 and parts[0] == "nar" and STORE_HASH.fullmatch(parts[1]) and NAR_NAME.fullmatch(parts[2]):
            if not fetch_artifact(parts[1]):
                return self.respond(404, b"cache miss\n")
            nar = CACHE / "nar" / parts[1] / parts[2]
            if not nar.is_file():
                return self.respond(404, b"not found\n")
            return self.respond_file(nar)
        return self.respond(404, b"not found\n")

# Backlog 128 (socketserver's 5 drops SYNs): past Nix's 5s connect-timeout that disables this substituter (#2226).
class CacheHTTPServer(http.server.ThreadingHTTPServer):
    request_queue_size = 128
    def handle_error(self, request, client_address):  # a client hanging up mid-response (probe/timeout) is routine, not a bug
        if not isinstance(sys.exc_info()[1], ConnectionError): super().handle_error(request, client_address)

class SocketHTTPServer(http.server.ThreadingHTTPServer):
    def server_bind(self): pass

    def server_activate(self): pass

    @classmethod
    def from_fd(cls, fd, handler):
        # Inherit systemd's listening socket; detect family from the socket.
        for family in (socket.AF_INET6, socket.AF_INET):
            try:
                sock = socket.fromfd(fd, family, socket.SOCK_STREAM)
                sock.getsockname()
                self = cls.__new__(cls)
                self.socket = sock
                self.socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                self.server_address = self.socket.getsockname()[:2]
                self.RequestHandlerClass = handler
                self.process_request_lock = threading.Lock()
                return self
            except OSError:
                try:
                    sock.close()
                except Exception:
                    pass
        raise OSError("could not inherit systemd socket")
SocketHTTPServer.handle_error = CacheHTTPServer.handle_error  # broken-pipe suppression, as above

if __name__ == "__main__":
    listen, repository = CONFIG["listen"], CONFIG["upstream"]["repository"]
    if listen["listen_fds"] >= 1 and listen["listen_pid"] == os.getpid():
        # FD 3 is the first socket passed by systemd (SD_LISTEN_FDS_START).
        server = SocketHTTPServer.from_fd(3, Handler)
        print(f"losos-ghcr-cache: serving {repository} via systemd socket activation", flush=True)
    else:
        print(f"losos-ghcr-cache: serving {repository} on http://{listen['host']}:{listen['port']}/", flush=True)
        server = CacheHTTPServer((listen["host"], listen["port"]), Handler)
    server.serve_forever()
