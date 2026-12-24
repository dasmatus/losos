"""A field's GraphQL answer held against its route's own, both ways round."""

from routes import request
from shape import KINDS


class Compared:
    """What differs between the two for one root field."""

    def __init__(self, shape, name):
        self.shape = shape
        self.name = name
        self.notes = set()
        self.refused = False
        self.values = 0

    def note(self, path, says):
        self.notes.add(f"{self.name}{path}: {says}")

    def walk(self, kind, rest, again, graph, path="", above=()):
        """`rest` and `again` are the route's answers before and after the
        GraphQL one: what changed between them is not held against it."""
        if kind["kind"] == "NON_NULL":
            if rest is None:
                self.note(path, "null or left out by the route, and the schema promises it")
                return
            kind = kind["ofType"]
        if rest is None:
            if graph is not None and again is None:
                self.note(path, f"nothing from the route, {graph!r:.80} from GraphQL")
        elif kind["kind"] == "LIST":
            self.items(kind["ofType"], rest, again, graph, path, above)
        elif kind["kind"] == "OBJECT":
            self.fields(kind["name"], rest, again, graph, path, above)
        else:
            self.leaf(kind["name"], rest, again, graph, path)

    def items(self, kind, rest, again, graph, path, above):
        if not isinstance(rest, list):
            self.note(path, f"the schema says a list, the route {rest!r:.80}")
            return
        for index, item in enumerate(rest):
            self.walk(
                kind, item, self.at(again, index), self.at(graph, index), f"{path}[]", above
            )
        if isinstance(graph, list) and len(graph) != len(rest) and rest == again:
            self.note(path, f"{len(rest)} from the route, {len(graph)} from GraphQL")

    def fields(self, name, rest, again, graph, path, above):
        if not isinstance(rest, dict):
            self.note(path, f"the schema says {name}, the route {rest!r:.80}")
            return
        declared = {field["name"] for field in self.shape.types[name]["fields"]}
        for key in sorted(rest.keys() - declared):
            self.note(f"{path}.{key}", f"not in {name}: the route says {rest[key]!r:.80}")
        for key, kind in self.shape.fields(name, above):
            self.walk(
                kind,
                rest.get(key),
                self.at(again, key),
                self.at(graph, key),
                f"{path}.{key}",
                (*above, name),
            )

    def leaf(self, name, rest, again, graph, path):
        self.values += 1
        wanted = KINDS.get(name)
        if wanted and (not isinstance(rest, wanted) or isinstance(rest, bool) != (wanted is bool)):
            self.note(path, f"the schema says {name}, the route {rest!r:.80}")
        # An error already says why a value is missing.
        if rest == again and graph != rest and not (graph is None and self.refused):
            self.note(path, f"{rest!r:.80} from the route, {graph!r:.80} from GraphQL")

    @staticmethod
    def at(value, key):
        """An item or a key, or None where there is none."""
        if isinstance(value, dict):
            return value.get(key)
        if isinstance(value, list) and isinstance(key, int) and key < len(value):
            return value[key]
        return None


def held(shape, caller, name, route, sent=None):
    """Asks for one field both ways; gives the status, how many
    values were compared, and what differs."""
    sent = sent or {}
    asked = request(route, sent)
    compared = Compared(shape, name)
    before, rest = caller.rest(*asked)
    _, answer = caller.graph(shape.document("Query", name, sent), sent)
    after, again = caller.rest(*asked)
    if not isinstance(answer, dict):
        return before, 0, [f"{name}: GraphQL answered {answer!r:.200}"]
    errors = answer.get("errors", [])
    if before != 200:
        said = [error.get("extensions", {}).get("status") for error in errors]
        if said[:1] not in ([before], [after]):
            compared.note("", f"{before} from the route, {errors!r:.300} from GraphQL")
        elif rest == again and errors[0]["message"] != sentence(rest, errors[0]["message"]):
            compared.note("", f"{rest!r:.200} from the route, {errors!r:.300} from GraphQL")
        return before, compared.values, sorted(compared.notes)
    for error in errors:
        steps = error.get("path", [])[1:]
        where = "".join("[]" if isinstance(step, int) else f".{step}" for step in steps)
        compared.note(where, f"error: {error['message']} {error.get('extensions', '')}")
    compared.refused = bool(errors)
    graph = (answer.get("data") or {}).get(name)
    compared.walk(shape.root("Query")[name]["type"], rest, again, graph)
    return before, compared.values, sorted(compared.notes)


def sentence(refusal, otherwise):
    """Why a route refused, or `otherwise` when it does not say."""
    said = refusal.get("error") if isinstance(refusal, dict) else None
    return said if isinstance(said, str) and said else otherwise
