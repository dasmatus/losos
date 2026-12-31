"""The internet of nix/tests/repair.nix: three registries' public sides and
OpenCode's model service, by their own names over TLS. Every question the
models get is kept, so the test can read what left the box."""

import http.server
import json
import ssl
import sys

PUBLIC = {"library/losos-notes", "library/losos-wiki"}
CERTIFICATE, KEY, KEPT = sys.argv[1:4]


def answer(prompt):
    """What a model says of the two services it is asked about."""
    if "SITE_DIR" in prompt:
        cause = "The server reads its folder from SITE_ROOT, and only SITE_DIR is set."
        change = {"name": "SITE_ROOT", "to": "/site"}
    else:
        cause = "The wiki may want to be told its mode."
        change = {"name": "WIKI_MODE", "to": "plain"}
    change |= {"service": "service-1", "set": "environment"}
    return {"cause": cause, "changes": [change], "sources": ["https://notes.example/docs/settings"]}


class Internet(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def say(self, status, body, kind="application/json", **headers):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        for name, value in headers.items():
            self.send_header(name.replace("_", "-"), value)
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        host = self.headers["Host"].split(":")[0]
        if "/token" in self.path or self.path.startswith("/realm"):
            # Anyone gets a token; what it opens is another question.
            self.say(200, {"token": self.path.rsplit("repository:", 1)[1].split(":")[0]})
        elif "/tags/list" in self.path:
            self.tags(host)
        else:
            self.say(404, {})

    def do_HEAD(self):
        self.say(404, b"")

    def tags(self, host):
        name = self.path.removeprefix("/v2/").split("/tags/")[0]
        realm = "auth.docker.io" if "docker" in host else host
        if "Authorization" not in self.headers:
            challenge = f'Bearer realm="https://{realm}/token",service="{host}"'
            self.say(401, {}, WWW_Authenticate=challenge)
        elif name in PUBLIC:
            self.say(200, {"name": name, "tags": ["latest"]})
        else:
            self.say(403, {})

    def do_POST(self):
        asked = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        with open(KEPT, "a") as kept:
            kept.write(json.dumps({"path": self.path, "asked": asked}) + "\n")
        if asked["model"].startswith("deepseek"):
            refusal = {"type": "FreeUsageLimitError", "message": "Free usage limit reached."}
            self.say(429, {"type": "error", "error": refusal}, retry_after="7200")
            return
        text = json.dumps(answer(json.dumps(asked["messages"])))
        part = {"id": "one", "object": "chat.completion.chunk", "created": 1, "model": asked["model"]}
        said = part | {"choices": [{"index": 0, "delta": {"role": "assistant", "content": text}}]}
        usage = {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        end = part | {"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}], "usage": usage}
        stream = "".join(f"data: {json.dumps(event)}\n\n" for event in [said, end]) + "data: [DONE]\n\n"
        self.say(200, stream.encode(), "text/event-stream")


context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(CERTIFICATE, KEY)
server = http.server.ThreadingHTTPServer(("0.0.0.0", 443), Internet)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
