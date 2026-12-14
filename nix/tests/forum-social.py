"""A tiny fediverse server for nix/tests/forum.nix: one account, an inbox
that keeps what it is sent, and a way to send signed activities.

    forum-social.py serve DIR CERT KEY        the account at https://social.test/users/zoe
    forum-social.py send URL FILE DIR         POST FILE to URL, signed with zoe's key
    forum-social.py check FILE                a delivery's signature checks out against
                                              the key its keyId names (fetched from the box)

The server's own certificate is signed by the test's CA, which the box
trusts; the box's is its own, so the requests the other way skip the check.
"""

import base64
import datetime
import email.utils
import hashlib
import http.server
import json
import os
import ssl
import sys
import urllib.parse
import urllib.request

from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding, rsa

ME = "https://social.test/users/zoe"
INSECURE = ssl.create_default_context()
INSECURE.check_hostname = False
INSECURE.verify_mode = ssl.CERT_NONE


def key(directory):
    path = os.path.join(directory, "key.pem")
    if not os.path.exists(path):
        k = rsa.generate_private_key(public_exponent=65537, key_size=2048)
        with open(path, "wb") as f:
            f.write(
                k.private_bytes(
                    serialization.Encoding.PEM,
                    serialization.PrivateFormat.PKCS8,
                    serialization.NoEncryption(),
                )
            )
    with open(path, "rb") as f:
        return serialization.load_pem_private_key(f.read(), password=None)


def actor(directory):
    public = (
        key(directory)
        .public_key()
        .public_bytes(serialization.Encoding.PEM, serialization.PublicFormat.SubjectPublicKeyInfo)
        .decode()
    )
    return {
        "@context": ["https://www.w3.org/ns/activitystreams", "https://w3id.org/security/v1"],
        "id": ME,
        "type": "Person",
        "preferredUsername": "zoe",
        "name": "Zoe",
        "inbox": ME + "/inbox",
        "outbox": ME + "/outbox",
        "endpoints": {"sharedInbox": "https://social.test/inbox"},
        "publicKey": {"id": ME + "#main-key", "owner": ME, "publicKeyPem": public},
    }


def serve(directory, cert, keyfile):
    os.makedirs(os.path.join(directory, "inbox"), exist_ok=True)
    doc = json.dumps(actor(directory)).encode()

    class Handler(http.server.BaseHTTPRequestHandler):
        # Every answer has its length: a TLS peer that closes without
        # close_notify, as Python's does, cuts off a body read to the end.
        protocol_version = "HTTP/1.1"

        def empty(self, status):
            self.send_response(status)
            self.send_header("Content-Length", "0")
            self.end_headers()

        def do_GET(self):
            if self.path.split("#")[0] == "/users/zoe":
                self.send_response(200)
                self.send_header("Content-Type", "application/activity+json")
                self.send_header("Content-Length", str(len(doc)))
                self.end_headers()
                self.wfile.write(doc)
            else:
                self.empty(404)

        def do_POST(self):
            body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            if self.path not in ("/inbox", "/users/zoe/inbox"):
                self.empty(404)
                return
            n = len(os.listdir(os.path.join(directory, "inbox")))
            record = {
                "path": self.path,
                "headers": {k.lower(): v for k, v in self.headers.items()},
                "body": body.decode(),
            }
            with open(os.path.join(directory, "inbox", f"{n:04}.json"), "w") as f:
                json.dump(record, f)
            self.empty(202)

    server = http.server.ThreadingHTTPServer(("0.0.0.0", 443), Handler)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(cert, keyfile)
    server.socket = context.wrap_socket(server.socket, server_side=True)
    server.serve_forever()


def send(url, path, directory):
    with open(path, "rb") as f:
        body = f.read()
    parsed = urllib.parse.urlsplit(url)
    date = email.utils.formatdate(usegmt=True)
    digest = "SHA-256=" + base64.b64encode(hashlib.sha256(body).digest()).decode()
    text = "\n".join(
        [
            f"(request-target): post {parsed.path}",
            f"host: {parsed.netloc}",
            f"date: {date}",
            f"digest: {digest}",
        ]
    )
    signature = base64.b64encode(key(directory).sign(text.encode(), padding.PKCS1v15(), hashes.SHA256())).decode()
    request = urllib.request.Request(
        url,
        data=body,
        method="POST",
        headers={
            "Host": parsed.netloc,
            "Date": date,
            "Digest": digest,
            "Content-Type": "application/activity+json",
            "Signature": f'keyId="{ME}#main-key",algorithm="rsa-sha256",'
            f'headers="(request-target) host date digest",signature="{signature}"',
        },
    )
    try:
        with urllib.request.urlopen(request, context=INSECURE) as answer:
            print(answer.status)
    except urllib.error.HTTPError as e:
        print(e.code)


def check(path):
    with open(path) as f:
        record = json.load(f)
    headers = record["headers"]
    fields = dict(
        part.split("=", 1) for part in headers["signature"].split(",")
    )
    fields = {k: v.strip('"') for k, v in fields.items()}
    body = record["body"].encode()
    digest = "SHA-256=" + base64.b64encode(hashlib.sha256(body).digest()).decode()
    assert headers["digest"] == digest, (headers["digest"], digest)
    when = email.utils.parsedate_to_datetime(headers["date"])
    assert abs((datetime.datetime.now(datetime.timezone.utc) - when).total_seconds()) < 3600
    lines = []
    for name in fields["headers"].split():
        if name == "(request-target)":
            lines.append(f"(request-target): post {record['path']}")
        else:
            lines.append(f"{name}: {headers[name]}")
    owner = fields["keyId"].split("#")[0]
    request = urllib.request.Request(owner, headers={"Accept": "application/activity+json"})
    with urllib.request.urlopen(request, context=INSECURE) as answer:
        doc = json.load(answer)
    assert doc["publicKey"]["id"] == fields["keyId"], doc["publicKey"]
    public = serialization.load_pem_public_key(doc["publicKey"]["publicKeyPem"].encode())
    public.verify(
        base64.b64decode(fields["signature"]),
        "\n".join(lines).encode(),
        padding.PKCS1v15(),
        hashes.SHA256(),
    )
    activity = json.loads(body)
    assert activity["actor"] == owner, (activity["actor"], owner)
    print(json.dumps(activity))


if __name__ == "__main__":
    command = sys.argv[1]
    if command == "serve":
        serve(*sys.argv[2:5])
    elif command == "send":
        send(*sys.argv[2:5])
    elif command == "check":
        check(sys.argv[2])
    else:
        raise SystemExit(f"unknown command {command}")
