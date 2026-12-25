# LosOS Repos over GraphQL, for the VM tests: a field by its name, with
# everything its type has. graph.nix puts REPOS_SCHEMA in front of this.
import json as repos_json
import shlex as repos_shlex

REPOS_GRAPH = "http://127.0.0.1:3000/api/graphql"


def repos_declared():
    """The schema's fields, {name: (kind, {argument: type}, type)}, and its
    types, {name: {member: type}}. The files hold one field to a line."""
    fields, types, inside = {}, {}, ""
    for line in map(str.strip, REPOS_SCHEMA.splitlines()):
        if line.endswith(" {"):
            inside = line.split()[-2]
        elif line[:1].isalpha():
            head, kind = line.split(" @route(")[0].rsplit(": ", 1)
            if inside in ("Query", "Mutation"):
                name, _, given = head.partition("(")
                pairs = [one.split(": ") for one in given.rstrip(")").split(", ") if one]
                fields[name] = (inside.lower(), dict(pairs), kind)
            else:
                types.setdefault(inside, {})[head] = kind
    return fields, types


def repos_picked(types, kind, deep=0):
    """`{ a b { c } }`: all a type has, or nothing for a scalar."""
    members = types.get(kind.strip("[]!"))
    if not members or deep >= 6:
        return ""
    each = [name + repos_picked(types, of, deep + 1) for name, of in members.items()]
    return " { " + " ".join(each) + " }"


def repos_body(field, given):
    """The body to post to /api/graphql."""
    fields, types = repos_declared()
    kind, arguments, returned = fields[field]
    taken = ", ".join(f"${name}: {arguments[name]}" for name in given)
    filled = ", ".join(f"{name}: ${name}" for name in given)
    call = f"{field}({filled})" if given else field
    query = f"{kind}{f'({taken})' if given else ''} {{ {call}{repos_picked(types, returned)} }}"
    return repos_json.dumps({"query": query, "variables": given})


def repos_flags(field, given=None):
    """The flags that make a curl ask for a field."""
    body = repos_shlex.quote(repos_body(field, given or {}))
    return f" -H 'Content-Type: application/json' -d {body}"


def repos_curl(field, given=None, token=None, extra="", url=REPOS_GRAPH, run=""):
    """The command that asks for a field; `extra` is more flags for its curl,
    and `run` goes in front of it."""
    if token:
        extra += f" -H 'Authorization: token {token}'"
    return f"{run} curl -sS {extra}{repos_flags(field, given)} {url}".strip()


def repos_answer(field, code, text):
    """(200, the field's value), or a refusal's (status, sentence). A page
    that is no answer of LosOS Repos's comes back as it is."""
    try:
        doc = text if isinstance(text, dict) else repos_json.loads(text)
    except ValueError:
        return code, text
    if "errors" not in doc:
        assert code == 200, (field, code, doc)
        return code, doc["data"][field]
    refused = doc["errors"][0]
    status = refused.get("extensions", {}).get("status", code)
    assert status != 200, f"the request itself is wrong: {doc}"
    return status, refused["message"]


def repos_ask(machine, field, given=None, **how):
    """Asks from `machine`: (status, value). `how` is repos_curl's."""
    how["extra"] = how.get("extra", "") + " -w '\\n%{http_code}'"
    text, code = machine.succeed(repos_curl(field, given, **how)).rsplit("\n", 1)
    return repos_answer(field, int(code), text)


def repos_ok(machine, field, given=None, **how):
    """The value of a field that must not be refused."""
    code, value = repos_ask(machine, field, given, **how)
    assert code == 200, (field, given, code, value)
    return value


def repos_at(repo, **more):
    """The arguments that name a repository, `owner/name`, and more."""
    owner, name = repo.split("/")
    return {"owner": owner, "repo": name, **more}
