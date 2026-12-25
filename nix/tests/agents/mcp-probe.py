"""A small MCP client: starts one server as a tool would, from the command and
arguments the tool was given, and makes a few calls."""

import json, subprocess, sys

command = json.loads(sys.argv[1])
calls = json.loads(sys.argv[2])
server = subprocess.Popen(
    command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
)

def ask(id, method, params=None):
    msg = {"jsonrpc": "2.0", "id": id, "method": method}
    if params is not None:
        msg["params"] = params
    server.stdin.write(json.dumps(msg) + "\n")
    server.stdin.flush()
    return json.loads(server.stdout.readline())

out = {"init": ask(0, "initialize", {
    "protocolVersion": "2025-06-18", "capabilities": {},
    "clientInfo": {"name": "probe", "version": "1"}})}
server.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
out["tools"] = ask(1, "tools/list")
out["calls"] = [
    ask(2 + i, "tools/call", {"name": name, "arguments": args})
    for i, (name, args) in enumerate(calls)
]
server.stdin.close()
server.wait(timeout=30)
print(json.dumps(out))
