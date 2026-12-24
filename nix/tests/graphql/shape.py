"""The schema as introspection tells it, and an answer held against it."""

import re
from pathlib import Path

NAMED = "kind name"
for _ in range(5):
    NAMED = f"kind name ofType {{ {NAMED} }}"
INTROSPECTION = f"""{{ __schema {{ types {{
  kind name fields {{ name args {{ defaultValue type {{ kind }} }} type {{ {NAMED} }} }}
}} }} }}"""

KINDS = {
    "String": str,
    "Boolean": bool,
    "Int": int,
    "Float": (int, float),
    "ID": str,
}


def routes(folder):
    """Every Query field's route, out of the .graphql files."""
    found = {}
    for file in sorted(Path(folder).glob("*.graphql")):
        text = re.sub(r'""".*?"""', "", file.read_text(), flags=re.S)
        text = re.sub(r'^\s*".*"\s*$', "", text, flags=re.M)
        for block in re.findall(r"^extend type Query \{(.*?)^\}", text, re.S | re.M):
            field = r'(\w+)\s*(?:\([^)]*\))?\s*:\s*[\[\]!\w]+\s*@route\(is: "(\w+) ([^"]+)"'
            for name, method, path in re.findall(field, block):
                found[name] = (method, path)
    return found


class Shape:
    def __init__(self, told):
        self.types = {one["name"]: one for one in told["__schema"]["types"]}

    def queries(self):
        """The Query fields nothing must be given to, by name."""
        return {
            field["name"]: field["type"]
            for field in self.types["Query"]["fields"]
            if not any(
                arg["type"]["kind"] == "NON_NULL" and arg["defaultValue"] is None
                for arg in field["args"]
            )
        }

    def fields(self, name, above):
        """An object's fields, but for those of a type it is already inside."""
        for field in self.types[name]["fields"]:
            if self.named(field["type"]) not in (*above, name):
                yield field["name"], field["type"]

    def named(self, kind):
        while kind.get("ofType"):
            kind = kind["ofType"]
        return kind["name"]

    def selection(self, kind, above=()):
        """Every field of a type, all the way down."""
        name = self.named(kind)
        if self.types[name]["kind"] != "OBJECT":
            return ""
        inside = (
            field + self.selection(of, (*above, name)) for field, of in self.fields(name, above)
        )
        return " { " + " ".join(inside) + " }"
