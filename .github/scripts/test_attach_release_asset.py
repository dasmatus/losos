"""attach-release-asset.sh against a GitHub in memory, whose lock is on."""

import json
import os
import subprocess
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

SCRIPT = Path(__file__).with_name("attach-release-asset.sh")


class GitHub(HTTPServer):
    """One published release. Editing its notes locks it, as on GitHub."""

    def __init__(self):
        super().__init__(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server_port}"
        self.release = {
            "id": 7,
            "draft": False,
            "immutable": False,
            "body": "What changed",
            "upload_url": f"{self.url}/upload{{?name,label}}",
        }
        self.assets = []


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def answer(self, code, value):
        body = json.dumps(value).encode()
        self.send_response(code)
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def read(self):
        return self.rfile.read(int(self.headers["content-length"]))

    def do_GET(self):
        listing = "/assets" in self.path
        self.answer(200, self.server.assets if listing else self.server.release)

    def do_POST(self):
        self.read()
        if self.server.release["immutable"]:
            self.answer(422, {"message": "Cannot upload assets to an immutable release."})
            return
        name = self.path.split("name=")[1]
        self.server.assets.append({"id": len(self.server.assets) + 1, "name": name})
        # Another workflow writes its own section while this one uploads.
        self.server.release["body"] = "What changed\n\nAnother app"
        self.answer(201, {})

    def do_PATCH(self):
        self.server.release.update(json.loads(self.read()), immutable=True)
        self.answer(200, self.server.release)


class AttachTest(unittest.TestCase):
    def setUp(self):
        self.github = GitHub()
        threading.Thread(target=self.github.serve_forever, daemon=True).start()
        self.addCleanup(self.github.server_close)
        self.addCleanup(self.github.shutdown)

    def attach(self):
        with tempfile.TemporaryDirectory() as folder:
            files = [Path(folder, "edge.iso"), Path(folder, "edge.iso.sha256")]
            for file in files:
                file.write_text("x")
            env = os.environ | {
                "GITHUB_API_URL": self.github.url,
                "GITHUB_REPOSITORY": "owner/name",
                "GH_TOKEN": "none",
                "TAG": "v1.0.0",
                "RELEASE_BODY": "The ISO for ${TAG}",
                "NO_PROXY": "127.0.0.1",
                "no_proxy": "127.0.0.1",
            }
            return subprocess.run(
                ["bash", SCRIPT, "edge", *files], env=env, capture_output=True, text=True, timeout=120
            )

    def test_every_file_is_up_before_the_notes_lock_the_release(self):
        done = self.attach()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        names = [asset["name"] for asset in self.github.assets]
        self.assertEqual(names, ["edge.iso", "edge.iso.sha256"])
        self.assertTrue(self.github.release["immutable"])

    def test_the_notes_keep_what_was_written_during_the_upload(self):
        self.attach()
        body = self.github.release["body"]
        self.assertTrue(body.startswith("What changed\n\nAnother app"), body)
        self.assertIn("The ISO for v1.0.0", body)

    def test_a_locked_release_is_left_alone(self):
        self.github.release["immutable"] = True
        done = self.attach()
        self.assertNotEqual(done.returncode, 0)
        self.assertEqual(self.github.release["body"], "What changed")


if __name__ == "__main__":
    unittest.main()
