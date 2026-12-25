"""The routes behind the root fields, as the .graphql files spell them, and
the REST request a field's arguments make on its own."""

import re
from pathlib import Path
from urllib.parse import quote, urlencode


def routes(folder, root="Query"):
    """The route of every field of Query, or of Mutation."""
    found = {}
    for file in sorted(Path(folder).glob("*.graphql")):
        text = re.sub(r'""".*?"""', "", file.read_text(), flags=re.S)
        text = re.sub(r'^\s*".*"\s*$', "", text, flags=re.M)
        for block in re.findall(rf"^extend type {root} \{{(.*?)^\}}", text, re.S | re.M):
            field = r'(\w+)\s*(?:\([^)]*\))?\s*:\s*[\[\]!\w]+\s*@route\(is: "(\w+) ([^"]+)"'
            for name, method, path in re.findall(field, block):
                found[name] = (method, path)
    return found


def word(value):
    """A value as a URL carries it."""
    return str(value).lower() if isinstance(value, bool) else str(value)


def request(route, sent):
    """The method, path and body a field's arguments make: one named in the
    path fills it, `input` is the body, and the rest is the query string."""
    method, pattern = route
    left = dict(sent)

    def fill(hole):
        return quote(word(left.pop(hole[1])), safe="/" if hole[2] else "")

    path = re.sub(r"\{(\w+)(:\.\*)?\}", fill, pattern)
    body = left.pop("input", None) if method != "GET" else None
    asked = {name: word(value) for name, value in left.items() if value is not None}
    return method, f"{path}?{urlencode(asked, quote_via=quote)}" if asked else path, body
