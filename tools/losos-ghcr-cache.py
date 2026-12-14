#!/usr/bin/env python3
"""Small on-demand Nix cache backed by the public GHCR OCI artifacts.

The publisher stores one signed narinfo/NAR pair at nix-cache:<store-hash>.
Nix talks to this process over HTTP; oras fetches an artifact only when Nix
asks for a path, and the signed narinfo is otherwise left intact. The URL
field is rewritten to this local server because it is not covered by the Nix
cache signature.
"""
import http.server
import os
import re
import shutil
import signal
import socket
import subprocess
import tempfile
import threading
import time
from pathlib import Path
from urllib.parse import urlsplit

REPOSITORY = os.environ.get("LOSOS_GHCR_CACHE", "ghcr.io/dasmatus/losos/nix-cache")
CACHE = Path(os.environ.get("LOSOS_GHCR_CACHE_DIR", "/var/cache/losos-ghcr-cache"))
HOST = os.environ.get("LOSOS_GHCR_CACHE_HOST", "127.0.0.1")
PORT = int(os.environ.get("LOSOS_GHCR_CACHE_PORT", "8787"))
# Behind the box's local copy (modules/cache.nix) this directory only bridges
# a narinfo request and the NAR request after it; the copy keeps the lasting
# one. Unset, artifacts are kept (the installer medium and CI).
KEEP_SECONDS = int(os.environ.get("LOSOS_GHCR_CACHE_KEEP_SECONDS", "0"))
# Hard ceiling on one artifact pull. Killing the process group (below) makes
# this a deadline that always fires; Nix gets a 404 and moves on.
PULL_TIMEOUT = int(os.environ.get("LOSOS_GHCR_CACHE_PULL_TIMEOUT", "600"))
STORE_HASH = re.compile(r"^[0-9a-df-np-sv-z]{32}$")
NAR_NAME = re.compile(r"^[0-9a-df-np-sv-z]{1,64}\.nar(?:\.(?:zst|xz|bz2))?$")
locks = {}
locks_guard = threading.Lock()
# A pull that timed out or failed N times in a row makes the next request for
# the same path answer 404 for a cooldown instead of trying again, so one bad
# artifact cannot hold a whole install hostage while Nix retries in a loop.
FAILURE_LIMIT = int(os.environ.get("LOSOS_GHCR_CACHE_FAILURE_LIMIT", "3"))
COOLDOWN_SECONDS = int(os.environ.get("LOSOS_GHCR_CACHE_COOLDOWN", "600"))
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


def pull_with_deadline(temporary, hash_value):
    """oras in its own process group, killed by group on timeout.

    subprocess.run(timeout=...) only SIGKILLs the child and relies on its
    pipes draining to observe the death; an oras wedged in a kernel loop was
    observed to outlive that path and spin for hours, taking the install's
    last substitute with it. Killing the process group and reaping the child
    here is the deadline that always fires.
    """
    proc = subprocess.Popen(
        ["oras", "pull", "--output", temporary, f"{REPOSITORY}:{hash_value}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        stdin=subprocess.DEVNULL,
        start_new_session=True,
    )
    try:
        return proc.wait(timeout=PULL_TIMEOUT)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
        raise
    except BaseException:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
        raise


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
                # Within the cooldown window: refuse without touching the
                # network, so Nix fails fast and the installer can say why
                # rather than waiting on a pull that wedges.
                return False
            if strikes >= FAILURE_LIMIT:
                # The cooldown expired: one fresh attempt, and only this
                # thread tries; concurrent requests wait on the path lock.
                failures[hash_value] = (strikes, time.time())
        CACHE.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="losos-oras-", dir=CACHE) as temporary:
            try:
                code = pull_with_deadline(temporary, hash_value)
            except subprocess.TimeoutExpired:
                print(f"losos-ghcr-cache: pull {hash_value} timed out after {PULL_TIMEOUT}s", flush=True)
                record_failure(hash_value)
                return False
            except OSError as err:
                print(f"losos-ghcr-cache: pull {hash_value} failed: {err}", flush=True)
                record_failure(hash_value)
                return False
            if code:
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


class Handler(http.server.BaseHTTPRequestHandler):
    server_version = "LosOS-GHCR-Cache/1"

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
                shutil.copyfileobj(source, self.wfile, length=1024 * 1024)

    def do_HEAD(self):
        self.do_GET()

    def do_GET(self):
        path = urlsplit(self.path).path.lstrip("/")
        if path == "nix-cache-info":
            return self.respond(200, b"StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 25\n",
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


class SocketHTTPServer(http.server.ThreadingHTTPServer):
    def server_bind(self):
        pass

    def server_activate(self):
        pass

    @classmethod
    def from_fd(cls, fd, handler):
        # Inherit a listening socket from systemd socket activation.
        # Detect family from the socket; systemd may pass IPv4 or IPv6.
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


if __name__ == "__main__":
    listen_fds = int(os.environ.get("LISTEN_FDS", "0") or "0")
    listen_pid = int(os.environ.get("LISTEN_PID", "0") or "0")
    if listen_fds >= 1 and listen_pid == os.getpid():
        # FD 3 is the first socket passed by systemd (SD_LISTEN_FDS_START).
        server = SocketHTTPServer.from_fd(3, Handler)
        print(f"losos-ghcr-cache: serving {REPOSITORY} via systemd socket activation", flush=True)
    else:
        print(f"losos-ghcr-cache: serving {REPOSITORY} on http://{HOST}:{PORT}/", flush=True)
        server = http.server.ThreadingHTTPServer((HOST, PORT), Handler)
    server.serve_forever()
