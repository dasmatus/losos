# A stand-in for Ollama on 127.0.0.1:11434, for nix/tests/chat-bots.nix.
#
# It answers the calls LosOS Tag makes (backend/src/tag/unsloth.rs) with a
# line picked by the words of the ask's question, and appends each request
# to $STATE_DIRECTORY/requests.jsonl for the test to read.
#
#   model.py PORT MODEL

import http.server
import json
import os
import sys

port, model = int(sys.argv[1]), sys.argv[2]
log = os.path.join(os.environ["STATE_DIRECTORY"], "requests.jsonl")

# The first words found in the question pick the answer.
ANSWERS = [
    ("release notes", "Draft for 0.9: new installer artwork, faster first boot, two fixes in the updater. @reviewer can you check it?"),
    ("can you check it", "Reads well. Name the two updater fixes, and mention that the old artwork is gone."),
    ("ask the stranger", "@stranger, over to you."),
    ("when is the freeze", "Peter said the freeze is on Friday."),
]


class Ollama(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def reply(self, kind, data):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.reply("application/json", json.dumps({"models": [{"name": model, "model": model}]}).encode())

    def do_POST(self):
        request = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
        if self.path == "/api/show":
            self.reply("application/json", json.dumps({"capabilities": ["completion", "tools"]}).encode())
            return
        with open(log, "a") as out:
            out.write(json.dumps(request) + "\n")
        question = request["messages"][-1]["content"].rsplit("Question: ", 1)[-1].lower()
        text = next((answer for words, answer in ANSWERS if words in question), "Noted.")
        events = [
            {"choices": [{"index": 0, "delta": {"role": "assistant", "content": text}, "finish_reason": None}]},
            {"choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}]},
        ]
        body = "".join(f"data: {json.dumps(event)}\n\n" for event in events) + "data: [DONE]\n\n"
        self.reply("text/event-stream", body.encode())


http.server.ThreadingHTTPServer(("127.0.0.1", port), Ollama).serve_forever()
