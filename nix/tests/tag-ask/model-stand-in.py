# A stand-in for Ollama on 127.0.0.1:11434, for nix/tests/tag-ask.nix.
#
# The VM cannot pull a model and a real one under TCG takes longer than the
# test may, so this answers the calls LosOS Tag makes (backend/src/tag/
# unsloth.rs): GET /api/tags and POST /api/show say the model is held and
# can call tools and think, and POST /v1/chat/completions streams Server-
# Sent Events the way Ollama does. The first round of a turn asks for two
# tools, `tag_config` and `losos_search`; once their results come back it
# answers with a line quoting what `tag_config` returned, so the test can
# tell that the box ran the tool and handed its result to the model.
#
#   model-stand-in.py PORT MODEL
#
# Every request is appended to $STATE_DIRECTORY/requests.jsonl.

import http.server
import json
import os
import sys

port, model = int(sys.argv[1]), sys.argv[2]
log_dir = os.environ.get("STATE_DIRECTORY", "/tmp")


class Ollama(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    @staticmethod
    def chunk(delta, finish=None):
        return {"choices": [{"index": 0, "delta": delta, "finish_reason": finish}]}

    def log_message(self, *args):
        pass

    def reply(self, body):
        data = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def body(self):
        return json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")

    def do_GET(self):
        if self.path == "/api/tags":
            self.reply({"models": [{"name": model, "model": model}]})
        else:
            self.send_error(404)

    def do_POST(self):
        if self.path == "/api/show":
            self.body()
            self.reply({"capabilities": ["completion", "tools", "thinking"]})
            return
        if self.path != "/v1/chat/completions":
            self.send_error(404)
            return
        request = self.body()
        with open(os.path.join(log_dir, "requests.jsonl"), "a") as log:
            log.write(json.dumps(request) + "\n")
        results = {}
        names = {}
        for m in request.get("messages", []):
            for call in m.get("tool_calls") or []:
                names[call.get("id")] = call["function"]["name"]
            if m.get("role") == "tool":
                results[names.get(m.get("tool_call_id"), "?")] = m.get("content") or ""
        if not results:
            events = [
                self.chunk({"role": "assistant", "reasoning": "The box can tell me who answers here."}),
                self.chunk(
                    {
                        "tool_calls": [
                            {
                                "index": 0,
                                "id": "call_0",
                                "type": "function",
                                "function": {"name": "tag_config", "arguments": "{}"},
                            },
                            {
                                "index": 1,
                                "id": "call_1",
                                "type": "function",
                                "function": {"name": "losos_search", "arguments": json.dumps({"query": "lake"})},
                            },
                        ]
                    }
                ),
                self.chunk({}, "tool_calls"),
            ]
        else:
            seen = results.get("tag_config", "")
            text = "From the box: " + " ".join(seen.split())[:400]
            events = [self.chunk({"role": "assistant", "content": text[i : i + 40]}) for i in range(0, len(text), 40)]
            events.append(self.chunk({}, "stop"))
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Connection", "close")
        self.end_headers()
        for event in events:
            self.wfile.write(b"data: " + json.dumps(event).encode() + b"\n\n")
            self.wfile.flush()
        self.wfile.write(b"data: [DONE]\n\n")
        self.wfile.flush()
        self.close_connection = True


http.server.ThreadingHTTPServer(("127.0.0.1", port), Ollama).serve_forever()
