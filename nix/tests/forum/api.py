with subtest("the GraphQL API refuses what a form of another site could send"):
    start = "mutation($input: TopicInput!) { startTopic(input: $input) { id } }"
    forged = {"input": {"category": "general", "title": "forged", "body": "x"}}
    asked = shlex.quote(json.dumps({"query": start, "variables": forged}))
    for extra in ["-H 'Sec-Fetch-Site: cross-site'", "-H 'Origin: https://evil.example'"]:
        _, error = graph(start, forged, f"-H 'Cookie: {MATUS}' {extra}")
        assert error["extensions"]["status"] == 403, (extra, error)
    code, body = call(API, f"-H 'Cookie: {MATUS}' -H 'Content-Type: text/plain' --data-binary {asked}")
    assert code == 415, (code, body)
    write = 'mutation { startTopic(input: { category: "general", title: "forged", body: "x" }) { id } }'
    code, body = call(API, f"-H 'Cookie: {MATUS}' -G --data-urlencode {shlex.quote('query=' + write)}")
    assert code == 405, (code, body)
    assert "forged" not in call("/forum/latest")[1]

with subtest("a visitor reads through it, and writes nothing"):
    read = "{ categories { slug } category(slug: \"lounge\") { category { kind } } topic(id: 1) { posts { author } } }"
    data, error = graph(read)
    assert error is None, error
    assert {"general", "lounge"} <= {c["slug"] for c in data["categories"]}, data
    assert data["category"]["category"]["kind"] == "channel", data
    assert [p["author"] for p in data["topic"]["posts"]] == ["matus", "eva"], data
    _, error = graph(start, forged)
    assert error["extensions"]["status"] == 401, error
    _, error = graph('{ writtenBy(name: "eva") { title } }')
    assert error["extensions"]["status"] == 401, error
    code, body = call(API, "-H 'Content-Type: application/json' --data-binary " + shlex.quote("#" * 20000))
    assert code == 401, (code, body)

with subtest("the routes from before it are gone"):
    for path in ["status", "categories", "c/lounge", "t/1", "comments?ref=x", "people/eva"]:
        code, _ = call(f"/api/forum/{path}", f"-H 'Cookie: {MATUS}'")
        assert code == 404, (path, code)
    for path in ["topics", "articles", "comments", "t/1/replies"]:
        code, _ = call(f"/api/forum/{path}", f"-H 'Cookie: {MATUS}' -H 'Content-Type: application/json' -d '{{}}'")
        assert code == 404, (path, code)
