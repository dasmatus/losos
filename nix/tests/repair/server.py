"""The internet of nix/tests/repair.nix: three registries' public sides and
OpenCode's model service, by their own names over TLS. Every question the
models get is kept, so the test can read what left the box."""

import http.server
import json
import ssl
import sys

PUBLIC = {"library/notes-site", "pages/wiki-site", "ihatemoney/ihatemoney"}
HUB = "hub.docker.com/v2/repositories/"
GITHUB = "raw.githubusercontent.com/spiral-project/ihatemoney/HEAD/"
# The README's file wants Docker itself, so the box has to leave it alone.
README = """# I hate money
```yaml
services:
  ihatemoney:
    image: ihatemoney/ihatemoney
    environment:
      - SQLALCHEMY_DATABASE_URI=sqlite:////database/readme.db
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
```
The code is at https://github.com/spiral-project/ihatemoney.
"""
# As the project has it (BSD licensed).
COMPOSE = """version: "3.9"
services:
  ihatemoney:
    image: ihatemoney/ihatemoney:latest
    container_name: ihatemoney
    environment:
      - ACTIVATE_DEMO_PROJECT=True
      - ADMIN_PASSWORD=
      - SECRET_KEY=tralala
      - SESSION_COOKIE_SECURE=True
      - SQLALCHEMY_DATABASE_URI=sqlite:////database/ihatemoney.db
      - PORT=8000
      - PUID=0
      - PGID=0
    volumes:
      - /path/to/local/dir/for/sqlite/db:/database
    ports:
      - "8000:8000"
    restart: unless-stopped
"""
WIKI = "```yaml\nservices:\n  wiki:\n    image: pages/wiki-site\n    environment: {WIKI_THEME: plain}\n```\n"
PAGES = {
    f"{HUB}ihatemoney/ihatemoney/": json.dumps({"full_description": README}),
    f"{HUB}pages/wiki-site/": json.dumps({"full_description": WIKI}),
    f"{GITHUB}docker-compose.yml": COMPOSE,
}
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
            self.page(host + self.path)

    def page(self, address):
        """A page of Docker Hub or GitHub."""
        self.keep({"page": address})
        if address in PAGES:
            self.say(200, PAGES[address].encode(), "text/plain")
        else:
            self.say(404, {})

    def keep(self, line):
        with open(KEPT, "a") as kept:
            kept.write(json.dumps(line) + "\n")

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
        self.keep({"path": self.path, "asked": asked})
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
