"""GitHub, GitLab and a site with pictures, for nix/tests/repos-outside.nix: HTTPS on
port 443, its answers from a folder.

    site.py FOLDER CERTIFICATE KEY

`FOLDER/api.github.com/repos/octo/garden/issues.json` answers the first page
of that path, and every later page is empty. Git reads a repository as plain
files. Each request is a line of FOLDER/asked: host, path, whether it had a
token.
"""

import http.server
import pathlib
import ssl
import sys
import urllib.parse

folder, certificate, key = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]


class Site(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        host = self.headers["Host"]
        url = urllib.parse.urlsplit(self.path)
        token = "token" if self.headers.get("Authorization") else "-"
        with open(folder / "asked", "a") as asked:
            print(host, self.path, token, file=asked)
        if host == "api.github.com" or url.path.startswith("/api/"):
            page = urllib.parse.parse_qs(url.query).get("page", ["1"])[0]
            return self.say(folder / host / f"{url.path[1:]}.json" if page == "1" else None, "application/json", b"[]")
        return self.say(folder / host / url.path[1:], "image/png" if url.path.endswith(".png") else "text/plain", None)

    def say(self, file, kind, otherwise):
        found = file is not None and file.is_file()
        body = file.read_bytes() if found else otherwise
        # An answer that was not written down is the site's 404.
        self.send_response(404 if body is None or (file is not None and not found) else 200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body or b"")))
        self.end_headers()
        self.wfile.write(body or b"")


server = http.server.ThreadingHTTPServer(("", 443), Site)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(certificate, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
