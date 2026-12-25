"""The schema as introspection tells it, and the documents that ask by it."""

NAMED = "kind name"
for _ in range(5):
    NAMED = f"kind name ofType {{ {NAMED} }}"
GIVEN = "kind name"
for _ in range(3):
    GIVEN = f"kind name ofType {{ {GIVEN} }}"
INTROSPECTION = f"""{{ __schema {{ types {{
  kind name fields {{ name args {{ name defaultValue type {{ {GIVEN} }} }} type {{ {NAMED} }} }}
}} }} }}"""

KINDS = {
    "String": str,
    "Boolean": bool,
    "Int": int,
    "Float": (int, float),
    "ID": str,
}


def spelled(kind):
    """A type as a document writes it: `[String!]!`."""
    if kind["kind"] == "NON_NULL":
        return spelled(kind["ofType"]) + "!"
    if kind["kind"] == "LIST":
        return f"[{spelled(kind['ofType'])}]"
    return kind["name"]


class Shape:
    def __init__(self, told):
        self.types = {one["name"]: one for one in told["__schema"]["types"]}

    def root(self, name):
        """The fields of Query or Mutation, by name."""
        return {field["name"]: field for field in self.types[name]["fields"]}

    def queries(self):
        """The Query fields nothing must be given to."""
        return {name for name, field in self.root("Query").items() if not self.needs(field)}

    def asking(self):
        """The Query fields that need an argument."""
        return self.root("Query").keys() - self.queries()

    @staticmethod
    def needs(field):
        return any(
            arg["type"]["kind"] == "NON_NULL" and arg["defaultValue"] is None
            for arg in field["args"]
        )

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

    def document(self, root, name, sent):
        """One root field with the arguments of `sent` as variables, and
        every field of its answer."""
        field = self.root(root)[name]
        kinds = {arg["name"]: spelled(arg["type"]) for arg in field["args"]}
        given = ", ".join(f"${arg}: {kinds[arg]}" for arg in sent)
        taken = ", ".join(f"{arg}: ${arg}" for arg in sent)
        asked = name + (f"({taken})" if sent else "") + self.selection(field["type"])
        return f"{root.lower()}{f'({given})' if sent else ''} {{ {asked} }}"
