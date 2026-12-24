"""One person on the LAN, asking the box over REST and over GraphQL."""

import json
import ssl
import time
import urllib.error
import urllib.parse
import urllib.request


class Caller:
    def __init__(self, base, cookie=None, headers=None):
        self.base = base
        self.headers = {**({"Cookie": cookie} if cookie else {}), **(headers or {})}
        self.tls = ssl.create_default_context()
        self.tls.check_hostname = False
        self.tls.verify_mode = ssl.CERT_NONE

    def wearing(self, headers):
        """The same caller, sending more headers."""
        return Caller(self.base, headers={**self.headers, **headers})

    def send(self, method, path, body=None, kind="application/json"):
        """The status, headers and body as text of one request."""
        headers = dict(self.headers)
        if body is not None:
            headers["Content-Type"] = kind
        request = urllib.request.Request(self.base + path, body, headers, method=method)
        try:
            with urllib.request.urlopen(request, timeout=900, context=self.tls) as answer:
                return answer.status, answer.headers, answer.read().decode()
        except urllib.error.HTTPError as refused:
            return refused.code, refused.headers, refused.read().decode()

    def rest(self, method, path, data=None):
        """A route's status and its JSON, or its text when it is none."""
        body = None if data is None else json.dumps(data).encode()
        status, _, text = self.send(method, path, body)
        try:
            return status, json.loads(text)
        except ValueError:
            return status, text

    def graph(self, query, variables=None):
        """The status and the answer of one GraphQL request."""
        return self.rest("POST", "/api/graphql", {"query": query, "variables": variables or {}})

    def graph_get(self, query):
        return self.rest("GET", "/api/graphql?" + urllib.parse.urlencode({"query": query}))

    def signed_in(self, name, password, patience=900):
        """This caller with a LosOS Login session, once it lets them in."""
        body = json.dumps({"username": name, "password": password}).encode()
        until = time.monotonic() + patience
        while True:
            status, headers, text = self.send("POST", "/auth/api/firstfactor", body)
            for cookie in headers.get_all("Set-Cookie") or []:
                if status == 200 and cookie.startswith("losos_session="):
                    return Caller(self.base, cookie.split(";")[0])
            assert time.monotonic() < until, (name, status, text)
            time.sleep(3)
