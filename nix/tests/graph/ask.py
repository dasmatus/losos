# Asks a GraphQL endpoint of the box, for the VM tests whose script takes
# this file in. Such a script imports json and shlex itself.


class Graph:
    """One endpoint. `send` runs curl with the arguments it is given and
    returns what curl printed."""

    def __init__(self, send, url):
        self.send = send
        self.url = url

    def answer(self, query, cookie=None, args="", **variables):
        """The HTTP status and the body, whatever they are. `cookie` is the
        session of who asks, and `args` are more arguments for curl."""
        if cookie:
            args += f" -H 'Cookie: {cookie}'"
        body = shlex.quote(json.dumps({"query": query, "variables": variables}))
        out = self.send(
            f"-X POST {args} -H 'Content-Type: application/json' -d {body}"
            f" -w '\\n%{{http_code}}' '{self.url}'"
        )
        text, code = out.rsplit("\n", 1)
        return int(code), text

    def ask(self, query, cookie=None, args="", **variables):
        """What the request's one field answers."""
        code, text = self.answer(query, cookie, args, **variables)
        assert code == 200, (query, variables, code, text)
        answer = json.loads(text)
        assert not answer.get("errors"), (query, variables, answer)
        (value,) = answer["data"].values()
        return value

    def refusal(self, query, cookie=None, args="", **variables):
        """Why the request's one field was refused: its route's `status` and
        `code`, and `error`, its words. HTTP itself says 200."""
        code, text = self.answer(query, cookie, args, **variables)
        assert code == 200, (query, variables, code, text)
        errors = json.loads(text).get("errors")
        assert errors, (query, variables, text)
        return {"error": errors[0]["message"], **errors[0]["extensions"]}
