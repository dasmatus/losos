def lines_of(extra="", **wanted):
    """Ask the log reader's GraphQL API for a page: the status and the body."""
    query = (
        "query($unit: String, $priority: Int, $span: String, $q: String)"
        " { logs(unit: $unit, priority: $priority, span: $span, q: $q)"
        " { sources unit older newer error lines { stamp unit pid priority message } } }"
    )
    body = shlex.quote(json.dumps({"query": query, "variables": wanted}))
    return call("/api/logs/graphql", f"-X POST -H 'Content-Type: application/json' -d {body} {extra}")


def page_of(body):
    """The page in an answer that went well."""
    said = json.loads(body)
    assert "errors" not in said, body[:2000]
    return said["data"]["logs"]


def refusal_of(body):
    """The message and the status of the answer's first error."""
    error = json.loads(body)["errors"][0]
    return error["message"], error["extensions"]["status"]


def check_endpoint(spare):
    """What the endpoint takes, and that the old route gives no lines."""
    # A GET with the query in its address reads.
    code, body = call("/api/logs/graphql?query=%7Blogs%7Bunit%7D%7D", spare)
    assert (code, page_of(body)) == (200, {"unit": "lososd"}), (code, body)
    code, body = call("/api/logs/graphql?query=%7Blogs%7Bunit%7D%7D")
    assert code == 401, (code, body)
    # What a form on another site can send is not taken.
    asked = shlex.quote(json.dumps({"query": "{ logs { unit } }"}))
    code, body = call("/api/logs/graphql", f"-X POST -H 'Content-Type: text/plain' -d {asked} {spare}")
    assert code == 415, (code, body)
    # A signed-out caller is refused before the request is read.
    code, body = call("/api/logs/graphql", "-X POST -H 'Content-Type: application/json' -d nonsense")
    assert code == 401, (code, body)
    code, body = call("/api/logs?unit=lososd&span=boot", spare)
    assert code == 404, (code, body[:500])
