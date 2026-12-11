#!/usr/bin/env python3
"""Render entrypoint for `losos-registrar serve`.

Render gives a long-lived web service, environment variables and an
ephemeral filesystem -- not NixOS, `/var/secrets` files or a systemd unit.
So this writes exactly what `modules/edge.nix` writes on a real edge (a
`tenants.json` whitelist plus one 0600 token file per tenant, under the
state directory) and then execs the registrar with production arguments,
listening on `0.0.0.0:$PORT` as Render requires. The authentication code
that runs is the registrar's own; this only materialises its inputs, the
same split as `edge/vercel/src/settings.rs`.

Tenants come from, in order:

* `LOSOS_TENANTS`: JSON object of `id -> {hostname, token, cluster?,
  market?}` (the `edge/vercel` shape), or
* `LOSOS_TENANT_TOKEN`: one bare token (Render `generateValue: true`
  generates this once) for `LOSOS_APPLIANCE_ID` (default `mattbox`) at
  `LOSOS_HOSTNAME` (default `mattbox.losos.cfd`), or
* neither: an empty whitelist. `/health` still answers, every box is
  refused with 401 -- a smoke test, not a deployment.
"""

import json
import os
import sys
from pathlib import Path

# Mirrors `token_fault` / `MIN_TOKEN_LEN` in edge/registrar/src/server.rs:
# a shorter or control-carrying token is refused by the registrar, so fail
# here with the reason instead of crashlooping on a silent 401.
MIN_TOKEN_LEN = 32

BINARY = "/usr/local/bin/losos-registrar"


def fail(msg: str) -> None:
    print(f"losos-edge-render: {msg}", file=sys.stderr, flush=True)
    raise SystemExit(1)


def check_token(token: object, where: str) -> str:
    if not isinstance(token, str):
        fail(f"{where}: token is not a string")
    token = token.strip()
    if len(token) < MIN_TOKEN_LEN:
        fail(
            f"{where}: token is {len(token)} characters, below the "
            f"{MIN_TOKEN_LEN}-character minimum the registrar enforces"
        )
    if any(ord(c) < 0x20 or ord(c) == 0x7F for c in token):
        fail(f"{where}: token carries a control character")
    return token


def check_id(appliance_id: str) -> str:
    # The id becomes a file name under tokens/; refuse anything that could
    # escape it (the registrar's DNS-label rules are stricter still).
    if (
        not appliance_id
        or "/" in appliance_id
        or "\\" in appliance_id
        or "\0" in appliance_id
        or appliance_id in (".", "..")
    ):
        fail(f"tenant id {appliance_id!r} cannot be used as a token file name")
    return appliance_id


def tenants_from_env() -> dict[str, tuple[str, str, bool, bool]]:
    """id -> (hostname, token, cluster, market) from the environment."""
    raw = os.environ.get("LOSOS_TENANTS", "").strip()
    if raw:
        try:
            parsed = json.loads(raw)
        except json.JSONDecodeError as e:
            fail(f"LOSOS_TENANTS is not valid JSON: {e}")
        if not isinstance(parsed, dict):
            fail("LOSOS_TENANTS must be a JSON object of tenants")
        tenants = {}
        for appliance_id, spec in parsed.items():
            if not isinstance(spec, dict):
                fail(f"LOSOS_TENANTS[{appliance_id!r}] is not an object")
            hostname = spec.get("hostname")
            if not isinstance(hostname, str) or not hostname.strip():
                fail(f"LOSOS_TENANTS[{appliance_id!r}]: missing hostname")
            tenants[check_id(appliance_id)] = (
                hostname.strip(),
                check_token(spec.get("token"), f"LOSOS_TENANTS[{appliance_id!r}]"),
                bool(spec.get("cluster", False)),
                bool(spec.get("market", False)),
            )
        return tenants

    token = os.environ.get("LOSOS_TENANT_TOKEN", "").strip()
    if token:
        appliance_id = check_id(
            os.environ.get("LOSOS_APPLIANCE_ID", "mattbox").strip() or "mattbox"
        )
        hostname = (
            os.environ.get("LOSOS_HOSTNAME", "mattbox.losos.cfd").strip()
            or "mattbox.losos.cfd"
        )
        return {
            appliance_id: (
                hostname,
                check_token(token, "LOSOS_TENANT_TOKEN"),
                False,
                False,
            )
        }

    print(
        "losos-edge-render: neither LOSOS_TENANTS nor LOSOS_TENANT_TOKEN is "
        "set; starting with an empty whitelist (every box gets 401)",
        file=sys.stderr,
        flush=True,
    )
    return {}


def write_private(path: Path, data: bytes) -> None:
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        os.write(fd, data)
    finally:
        os.close(fd)


def materialise(state: Path, tenants: dict) -> Path:
    tokens = state / "tokens"
    tokens.mkdir(parents=True, exist_ok=True)
    os.chmod(tokens, 0o700)
    whitelist = {}
    for appliance_id, (hostname, token, cluster, market) in sorted(tenants.items()):
        token_file = tokens / appliance_id
        write_private(token_file, token.encode())
        whitelist[appliance_id] = {
            "hostname": hostname,
            "token_file": str(token_file),
            "cluster": cluster,
            "market": market,
        }
    tenants_file = state / "tenants.json"
    write_private(
        tenants_file, (json.dumps(whitelist, indent=2) + "\n").encode()
    )
    return tenants_file


def main() -> None:
    state = Path(os.environ.get("LOSOS_STATE_DIR", "/var/lib/losos-edge"))
    state.mkdir(parents=True, exist_ok=True)
    tenants = tenants_from_env()
    tenants_file = materialise(state, tenants)

    port = os.environ.get("PORT", "10000").strip()
    if not (port.isdigit() and 1 <= int(port) <= 65535):
        fail(f"PORT {port!r} is not a port number")

    argv = [
        BINARY,
        "serve",
        "--listen",
        f"0.0.0.0:{port}",
        "--registry",
        str(state / "registry.json"),
        # Loopback inside the container only: on a real edge Traefik polls
        # this for routes. Nothing funnels traffic here on Render, and the
        # registrar binds it unconditionally, so it stays occupied.
        "--traefik-provider-listen",
        "127.0.0.1:8090",
        "--tunnel-config",
        str(state / "tunnel.json"),
        "--port-range",
        os.environ.get("LOSOS_PORT_RANGE", "50000-50100"),
        "--tenants-file",
        str(tenants_file),
        "--heartbeat-ttl",
        os.environ.get("LOSOS_HEARTBEAT_TTL", "120s"),
        "--reconcile-interval",
        os.environ.get("LOSOS_RECONCILE_INTERVAL", "15s"),
        "--compute-windows-file",
        str(state / "compute-windows.json"),
    ]
    print(
        f"losos-edge-render: {len(tenants)} tenant(s) whitelisted, "
        f"listening on 0.0.0.0:{port}",
        file=sys.stderr,
        flush=True,
    )
    os.execv(BINARY, argv)


if __name__ == "__main__":
    main()
