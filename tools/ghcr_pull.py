#!/usr/bin/env python3
"""Pull one published narinfo/NAR pair from GHCR with aria2c, no OCI client.

The publisher (nix-cache-push) pushes the two signed files as raw OCI layers
titled by filename: `<store-hash>.narinfo` and the NAR its URL line names.
Resolving a tag's manifest needs the registry's bearer-token exchange, which
urllib does; the layer blobs are then downloaded by aria2c under their layer
titles, which is the layout the cache server expects in its staging directory.
"""
import json
import os
import re
import signal
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ACCEPT = ", ".join([
    "application/vnd.oci.image.manifest.v1+json",
    "application/vnd.docker.distribution.manifest.v2+json",
    "application/vnd.oci.image.index.v1+json",
])
TITLE = "org.opencontainers.image.title"
_TOKEN_CACHE = {}  # (registry, name) -> (token, monotonic expiry); a burst of pulls must not re-exchange tokens per hash


def _get(url, token="", accept="", timeout=30):
    headers = {}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    if accept:
        headers["Accept"] = accept
    request = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, response.headers, response.read()
    except urllib.error.HTTPError as error:
        return error.code, error.headers, error.read()


def _token(registry, name, tag, timeout):
    """Bearer token for pulling name:tag, or "" when the registry asks for none."""
    cached = _TOKEN_CACHE.get((registry, name))
    if cached and cached[1] > time.monotonic():
        return cached[0]
    status, headers, _ = _get(f"{registry}/v2/{name}/manifests/{tag}", timeout=timeout)
    if status == 200:
        token, ttl = "", 240
    else:
        challenge = dict(re.findall(r'(\w+)="([^"]*)"', headers.get("WWW-Authenticate", "")))
        if "realm" not in challenge:
            raise OSError(f"{registry} issued no token challenge for {name}:{tag} (HTTP {status})")
        query = urllib.parse.urlencode({
            "service": challenge.get("service", ""),
            "scope": challenge.get("scope", f"repository:{name}:pull"),
        })
        status, _, body = _get(f"{challenge['realm']}?{query}", timeout=timeout)
        if status != 200:
            raise OSError(f"token request for {name} failed: HTTP {status}")
        data = json.loads(body)
        token = data.get("token") or data.get("access_token") or ""
        ttl = min(int(data.get("expires_in") or 120), 240)
    _TOKEN_CACHE[(registry, name)] = (token, time.monotonic() + ttl)
    return token


def _manifest(registry, name, reference, token, timeout):
    status, _, body = _get(f"{registry}/v2/{name}/manifests/{reference}", token, ACCEPT, timeout)
    if status != 200:
        raise OSError(f"manifest {name}:{reference} failed: HTTP {status}")
    data = json.loads(body)
    if "manifests" in data:  # an index: resolve its first entry's manifest instead
        return _manifest(registry, name, data["manifests"][0]["digest"], token, timeout)
    return data


def _download(downloader, url, destination, token, timeout):
    """aria2c in its own process group, killed by group on timeout.

    The deadline is the process group, not subprocess.run(timeout=...): that
    only SIGKILLs the child and relies on its pipes draining to observe the
    death, which a downloader wedged in a kernel loop was observed to outlive
    for hours, holding an install hostage. Killing the group always fires.
    """
    args = [downloader, "--no-conf", "--console-log-level=error", "--summary-interval=0",
            "--allow-overwrite=true", "--auto-file-renaming=false", "--max-tries=1", "--disk-cache=0", "--max-connection-per-server=1",
            f"--timeout={timeout}", f"--connect-timeout={min(timeout, 30)}",
            f"--dir={destination.parent}", f"--out={destination.name}"]
    if token:
        args.append(f"--header=Authorization: Bearer {token}")
    args.append(url)
    proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                            stdin=subprocess.DEVNULL, start_new_session=True)
    try:
        return proc.wait(timeout=timeout) == 0
    except BaseException:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
        raise


def _is_narinfo(path):
    with path.open("rb") as source:
        return source.read(10) == b"StorePath:"


def _titled(destination, tag):
    """True when destination holds <tag>.narinfo and the NAR its URL names.

    Layers titled by the publisher already land under those names. Untitled
    layers land by digest instead; the narinfo is then the one text layer,
    and both files are renamed to the names the server looks for.
    """
    if [p.name for p in destination.glob("*.narinfo")] == [f"{tag}.narinfo"]:
        return True
    layers = [p for p in destination.iterdir() if p.is_file() and not p.name.endswith(".aria2")]
    narinfos = [p for p in layers if _is_narinfo(p)]
    blobs = [p for p in layers if p not in narinfos]
    if len(narinfos) != 1 or len(blobs) != 1:
        return False
    lines = narinfos[0].read_text(encoding="utf-8").splitlines()
    urls = [line[5:].strip() for line in lines if line.startswith("URL: ")]
    if len(urls) != 1:
        return False
    nar_name = Path(urllib.parse.urlsplit(urls[0]).path).name
    if not nar_name:
        return False
    narinfos[0].replace(destination / f"{tag}.narinfo")
    blobs[0].replace(destination / nar_name)
    return True


def pull(repository, tag, destination, downloader="aria2c", timeout=600, registry_url=""):
    """Download tag's layers into destination; True only when both files land.

    Prints why and returns False on any failure (registry, download, layout),
    so the caller answers Nix a plain cache miss and records the failure.
    """
    destination = Path(destination)
    host, _, name = repository.removeprefix("https://").strip("/").partition("/")
    registry = registry_url or f"https://{host}"
    request_timeout = min(timeout, 30)
    try:
        token = _token(registry, name, tag, request_timeout)
        layers = _manifest(registry, name, tag, token, request_timeout).get("layers") or []
        if not layers:
            print(f"losos-ghcr-cache: {repository}:{tag} has no layers", flush=True)
            return False
        for layer in layers:
            title = Path(layer.get("annotations", {}).get(TITLE, "")).name
            filename = title or layer["digest"].split(":", 1)[-1]
            url = f"{registry}/v2/{name}/blobs/{layer['digest']}"
            if not _download(downloader, url, destination / filename, token, timeout):
                print(f"losos-ghcr-cache: aria2c failed on {layer['digest']} of {repository}:{tag}", flush=True)
                return False
    except subprocess.TimeoutExpired:
        print(f"losos-ghcr-cache: pull {tag} timed out after {timeout}s", flush=True)
        return False
    except (KeyError, OSError, ValueError) as error:  # ValueError covers bad JSON
        print(f"losos-ghcr-cache: pull {tag} failed: {error}", flush=True)
        return False
    return _titled(destination, tag)
