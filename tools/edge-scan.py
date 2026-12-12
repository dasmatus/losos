#!/usr/bin/env python3
"""Probe hosts for a LosOS edge gateway that does not manage boxes.

A registrar built without box management answers the manage routes with
404 and this exact body (edge/registrar/src/server/manage.rs, off()).

    {"error":"this edge does not manage boxes"}

    tools/edge-scan.py losos-edge.dasmat.us
    tools/edge-scan.py --ports 443,80 example.com 192.0.2.10
    tools/edge-scan.py --targets-file hosts.txt --output matches.jsonl
    cat hosts.txt | tools/edge-scan.py --stdin
    tools/edge-scan.py 192.0.2.0/24 --max-targets 256

Targets may be host names, IPs, host:port, URLs, or CIDRs. Bare hosts
are probed on each port in --ports (443 over HTTPS, 80 over HTTP, any
other port over HTTP). A URL is probed at its own scheme and port
only. CIDR expansion stops past --max-targets addresses, so a stray
large range fails fast instead of sweeping the whole IPv4 space.

Matches print as JSON lines to stdout (or --output). Counts and probe
errors go to stderr. One small GET per target and port at
--concurrency workers, with a plain User-Agent naming this tool.
"""

import argparse
import http.client
import ipaddress
import json
import ssl
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed
from urllib.parse import urlsplit

FINGERPRINT = "this edge does not manage boxes"
DEFAULT_PATH = "/manage/api/boxes"
USER_AGENT = "losos-edge-scan/1"
MAX_BODY = 16 * 1024


def scheme_for_port(port):
    return "https" if port == 443 else "http"


def is_edge_answer(status, body):
    """True only for the registrar's exact off() answer."""
    if status != 404:
        return False
    try:
        return json.loads(body) == {"error": FINGERPRINT}
    except (ValueError, TypeError):
        return False


def parse_target(raw, ports):
    """Expand one target string into (scheme, host, port) probes."""
    raw = raw.strip()
    if not raw or raw.startswith("#"):
        return []

    if "://" in raw:
        parts = urlsplit(raw)
        if not parts.hostname:
            raise ValueError(f"no host in {raw!r}")
        port = parts.port or (443 if parts.scheme == "https" else 80)
        return [(parts.scheme, parts.hostname, port)]

    if "/" in raw:
        try:
            network = ipaddress.ip_network(raw, strict=False)
        except ValueError:
            network = None
        if network is not None:
            hosts = list(network.hosts()) if network.num_addresses > 1 else list(network)
            return [
                (scheme_for_port(port), str(ip), port)
                for ip in hosts
                for port in ports
            ]
        raise ValueError(f"bad CIDR {raw!r}")

    if raw.startswith("[") and "]" in raw:
        host, _, rest = raw[1:].partition("]")
        port = int(rest[1:]) if rest.startswith(":") else None
    elif raw.count(":") == 1:
        host, _, port_text = raw.partition(":")
        try:
            port = int(port_text)
        except ValueError:
            raise ValueError(f"bad port in {raw!r}") from None
    else:
        host, port = raw, None

    if port is not None:
        return [(scheme_for_port(port), host, port)]
    return [(scheme_for_port(p), host, p) for p in ports]


def expand_targets(raw_targets, ports, max_targets):
    probes = []
    seen = set()
    for raw in raw_targets:
        for probe in parse_target(raw, ports):
            if probe not in seen:
                seen.add(probe)
                probes.append(probe)
    if len(probes) > max_targets:
        raise ValueError(
            f"{len(probes)} probes exceeds --max-targets {max_targets}; "
            "pass an explicit target list or raise the cap on purpose"
        )
    return probes


def probe(scheme, host, port, path, timeout, insecure):
    """One GET. Returns a match dict, or None when the host answers
    anything else. Raises OSError/http.client.HTTPException on failure."""
    context = None
    if scheme == "https":
        context = (
            ssl._create_unverified_context()
            if insecure
            else ssl.create_default_context()
        )
        conn = http.client.HTTPSConnection(host, port, timeout=timeout, context=context)
    else:
        conn = http.client.HTTPConnection(host, port, timeout=timeout)
    try:
        conn.request("GET", path, headers={"User-Agent": USER_AGENT, "Accept": "application/json"})
        resp = conn.getresponse()
        body = resp.read(MAX_BODY + 1)
        status = resp.status
    finally:
        conn.close()
    if is_edge_answer(status, body):
        return {"url": f"{scheme}://{host}:{port}{path}", "host": host, "port": port, "status": status}
    return None


def self_test():
    good = b'{"error":"this edge does not manage boxes"}'
    assert is_edge_answer(404, good)
    assert is_edge_answer(404, b'{ "error" : "this edge does not manage boxes" }')
    assert not is_edge_answer(200, good)
    assert not is_edge_answer(401, b'{"error":"sign in with this edge\'s manage key"}')
    assert not is_edge_answer(404, b'{"error":"no such file"}')
    assert not is_edge_answer(404, b'{"error":"this edge does not manage boxes","x":1}')
    assert not is_edge_answer(404, b"not json")
    assert parse_target("example.com", [443, 80]) == [
        ("https", "example.com", 443),
        ("http", "example.com", 80),
    ]
    assert parse_target("https://example.com", [443, 80]) == [("https", "example.com", 443)]
    assert parse_target("example.com:8443", [443, 80]) == [("http", "example.com", 8443)]
    assert len(parse_target("192.0.2.0/30", [443])) == 2
    print("self-test ok")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("targets", nargs="*", help="hosts, IPs, host:port, URLs or CIDRs")
    parser.add_argument("--targets-file", help="file with one target per line")
    parser.add_argument("--stdin", action="store_true", help="read targets from stdin")
    parser.add_argument("--ports", default="443,80", help="ports for bare hosts (default 443,80)")
    parser.add_argument("--path", default=DEFAULT_PATH, help=f"probe path (default {DEFAULT_PATH})")
    parser.add_argument("--concurrency", type=int, default=16)
    parser.add_argument("--timeout", type=float, default=5.0)
    parser.add_argument("--max-targets", type=int, default=65536)
    parser.add_argument("--insecure", action="store_true", help="skip TLS verification (IP targets)")
    parser.add_argument("--output", help="write matches to this file instead of stdout")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    try:
        ports = [int(p) for p in args.ports.split(",") if p.strip()]
    except ValueError:
        parser.error("--ports must be a comma list of numbers")
    if not ports or any(not 1 <= p <= 65535 for p in ports):
        parser.error("--ports values must be in 1..65535")

    raw_targets = list(args.targets)
    if args.targets_file:
        with open(args.targets_file, encoding="utf-8") as f:
            raw_targets += [line.strip() for line in f if line.strip() and not line.startswith("#")]
    if args.stdin:
        raw_targets += [line.strip() for line in sys.stdin if line.strip()]

    if not raw_targets:
        parser.error("give at least one target, --targets-file or --stdin")

    try:
        probes = expand_targets(raw_targets, ports, args.max_targets)
    except ValueError as e:
        print(f"edge-scan: {e}", file=sys.stderr)
        return 2

    out = open(args.output, "w", encoding="utf-8") if args.output else sys.stdout
    matched = 0
    failed = 0
    try:
        with ThreadPoolExecutor(max_workers=max(1, args.concurrency)) as pool:
            futures = {
                pool.submit(probe, scheme, host, port, args.path, args.timeout, args.insecure): (scheme, host, port)
                for scheme, host, port in probes
            }
            for future in as_completed(futures):
                scheme, host, port = futures[future]
                try:
                    hit = future.result()
                except Exception as e:
                    failed += 1
                    print(f"edge-scan: {scheme}://{host}:{port} {type(e).__name__}: {e}", file=sys.stderr)
                    continue
                if hit is not None:
                    matched += 1
                    out.write(json.dumps(hit) + "\n")
                    out.flush()
    finally:
        if args.output:
            out.close()

    print(f"edge-scan: probed {len(probes)}, matched {matched}, failed {failed}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
