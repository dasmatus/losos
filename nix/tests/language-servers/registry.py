"""GitHub with a release of Mason's registry, and npm, for a box without
internet: `registry.py PORT FOLDER`, the folder holding the npm packages as
`<name>-<version>.tgz`."""

import base64
import hashlib
import io
import json
import pathlib
import sys
import zipfile
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT, FOLDER = int(sys.argv[1]), pathlib.Path(sys.argv[2])
RELEASES = "/mason-org/mason-registry/releases"

packages = {}
for file in FOLDER.glob("*.tgz"):
    name, version = file.stem.rsplit("-", 1)
    packages[name] = (version, file.read_bytes())


def entry(name, languages, source, **more):
    return {"name": name, "languages": languages, "categories": ["LSP"], "source": {"id": source, **more}}


REGISTRY = [
    entry("basedpyright", ["Python"], f"pkg:pypi/basedpyright@{packages['browser-basedpyright'][0]}"),
    entry("gopls", ["Go"], "pkg:golang/golang.org/x/tools/gopls@v0.21.0"),
    entry(
        "typescript-language-server",
        ["TypeScript", "JavaScript"],
        "pkg:npm/typescript-language-server@6.1.0",
        extra_packages=[f"typescript@{packages['typescript'][0]}"],
    ),
]
packed = io.BytesIO()
with zipfile.ZipFile(packed, "w", zipfile.ZIP_DEFLATED) as archive:
    archive.writestr("registry.json", json.dumps(REGISTRY))
answers = {
    f"{RELEASES}/download/day/registry.json.zip": packed.getvalue(),
    f"{RELEASES}/download/day/checksums.txt": f"{hashlib.sha256(packed.getvalue()).hexdigest()}  registry.json.zip\n".encode(),
}
for name, (version, content) in packages.items():
    integrity = "sha512-" + base64.b64encode(hashlib.sha512(content).digest()).decode()
    about = {"dist": {"tarball": f"http://127.0.0.1:{PORT}/{name}.tgz", "integrity": integrity}}
    answers[f"/{name}/{version}"] = json.dumps(about).encode()
    answers[f"/{name}.tgz"] = content


class Answer(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == f"{RELEASES}/latest":
            self.send_response(302)
            self.send_header("Location", f"http://127.0.0.1:{PORT}{RELEASES}/tag/day")
            self.end_headers()
            return
        body = answers.get(self.path)
        self.send_response(404 if body is None else 200)
        self.send_header("Content-Length", str(len(body or b"")))
        self.end_headers()
        self.wfile.write(body or b"")


HTTPServer(("127.0.0.1", PORT), Answer).serve_forever()
