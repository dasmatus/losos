with subtest("a blog post, found on the fediverse"):
    code, to = form("/blog/matus/new", MATUS, {
        "title": "Hello, fediverse",
        "summary": "The first post from this box.",
        "body": "# Hello\n\nThis box now has a **blog**.\n\n<Callout>It is MDX.</Callout>\n",
    })
    assert code == 303 and "/blog/matus/hello-fediverse" in to, (code, to)
    code, to = form("/blog/matus/new", EVA, {"title": "Not mine", "body": "x"})
    assert code == 403 or "failed=" in to, (code, to)
    assert "Not mine" not in call("/blog/matus")[1]
    code, page = call("/blog/matus/hello-fediverse")
    assert code == 200 and "<strong>blog</strong>" in page, page[:3000]
    status = box.succeed(
        f"curl -s --unix-socket {SOCKET} -G --data-urlencode 'query={{ status {{ federating }} }}' http://forum{API}"
    )
    assert json.loads(status)["data"]["status"]["federating"], status
    out = social.succeed(
        "curl -sk -w '\\n%{http_code}' 'https://mattbox.test/.well-known/webfinger?resource=acct:matus@mattbox.test'"
    )
    body, code = out.rsplit("\n", 1)
    assert code == "200", (code, body)
    finger = json.loads(body)
    assert finger["subject"] == "acct:matus@mattbox.test", finger
    actor = json.loads(social.succeed(
        "curl -sk -H 'Accept: application/activity+json' https://mattbox.test/blog/matus"
    ))
    assert actor["id"] == "https://mattbox.test/blog/matus", actor
    assert actor["inbox"] == "https://mattbox.test/blog/matus/inbox", actor
    assert "BEGIN PUBLIC KEY" in actor["publicKey"]["publicKeyPem"], actor
    outbox = json.loads(social.succeed(
        "curl -sk -H 'Accept: application/activity+json' https://mattbox.test/blog/matus/outbox"
    ))
    assert outbox["totalItems"] == 1, outbox

with subtest("zoe follows, and the box answers and delivers, signed"):
    follow = {
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": "https://social.test/follows/1",
        "type": "Follow",
        "actor": "https://social.test/users/zoe",
        "object": "https://mattbox.test/blog/matus",
    }
    social.succeed(f"echo {shlex.quote(json.dumps(follow))} > /tmp/follow.json")
    # Unsigned, and signed by a key that is not zoe's: refused.
    out = social.succeed(
        "curl -sk -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/activity+json' "
        "--data-binary @/tmp/follow.json https://mattbox.test/blog/matus/inbox"
    )
    assert out == "401", out
    social.succeed("mkdir -p /tmp/stranger")
    out = social.succeed("forum-social send https://mattbox.test/blog/matus/inbox /tmp/follow.json /tmp/stranger").strip()
    assert out == "400", out
    # The Forum has the file open on its own engine, so SQLite asks a copy.
    box.succeed("losos-copy-db /var/lib/losos-forum/forum.sqlite /tmp/forum-copy")
    assert box.succeed("sqlite3 /tmp/forum-copy 'SELECT COUNT(*) FROM followers'").strip() == "0"
    out = social.succeed("forum-social send https://mattbox.test/blog/matus/inbox /tmp/follow.json /var/lib/social").strip()
    assert out == "202", out
    social.wait_until_succeeds("ls /var/lib/social/inbox | grep -q json", timeout=90)
    accept = delivered("Accept")
    assert accept and accept["object"]["id"] == follow["id"], accept

    code, to = form("/blog/matus/new", MATUS, {
        "title": "Second post",
        "body": "Followers get this one.",
    })
    assert code == 303, (code, to)
    social.wait_until_succeeds("test $(ls /var/lib/social/inbox | wc -l) -ge 2", timeout=90)
    create = delivered("Create")
    assert create and create["object"]["id"] == "https://mattbox.test/blog/matus/second-post", create
    assert "Followers get this one." in create["object"]["content"], create

with subtest("zoe's reply is a comment, and her Delete takes it away"):
    reply = {
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": "https://social.test/activities/7",
        "type": "Create",
        "actor": "https://social.test/users/zoe",
        "object": {
            "id": "https://social.test/notes/7",
            "type": "Note",
            "attributedTo": "https://social.test/users/zoe",
            "inReplyTo": "https://mattbox.test/blog/matus/hello-fediverse",
            "content": "<p>Congratulations <script>alert(1)</script>on the new blog!</p>",
        },
    }
    social.succeed(f"echo {shlex.quote(json.dumps(reply))} > /tmp/reply.json")
    out = social.succeed("forum-social send https://mattbox.test/blog/matus/inbox /tmp/reply.json /var/lib/social").strip()
    assert out == "202", out
    code, page = call("/blog/matus/hello-fediverse")
    assert "Congratulations" in page and "on the new blog!" in page, page[-4000:]
    assert "alert(1)</script>" not in page, "the remote script came through"
    posts = comments("blog:matus/hello-fediverse")
    assert [p["author"] for p in posts] == ["@zoe@social.test"], posts
    # Eva comments from the page's own form too.
    code, _ = form("/blog/matus/hello-fediverse/comments", EVA, {"body": "Welcome to the blogs."})
    assert code == 303, code
    posts = comments("blog:matus/hello-fediverse")
    assert len(posts) == 2, posts

    delete = {
        "id": "https://social.test/activities/8",
        "type": "Delete",
        "actor": "https://social.test/users/zoe",
        "object": {"id": "https://social.test/notes/7", "type": "Tombstone"},
    }
    social.succeed(f"echo {shlex.quote(json.dumps(delete))} > /tmp/delete.json")
    out = social.succeed("forum-social send https://mattbox.test/blog/matus/inbox /tmp/delete.json /var/lib/social").strip()
    assert out == "202", out
    posts = comments("blog:matus/hello-fediverse")
    assert [p["author"] for p in posts] == ["eva"], posts

    # Put zoe's comment back for the pictures.
    reply["id"] = "https://social.test/activities/9"
    reply["object"]["id"] = "https://social.test/notes/9"
    reply["object"]["content"] = "<p>Congratulations on the new blog!</p>"
    social.succeed(f"echo {shlex.quote(json.dumps(reply))} > /tmp/reply.json")
    out = social.succeed("forum-social send https://mattbox.test/blog/matus/inbox /tmp/reply.json /var/lib/social").strip()
    assert out == "202", out

with subtest("the comment contract other apps use"):
    say = "mutation($input: CommentInput!) { comment(input: $input) { topic { category ref } } }"
    said = {"ref": "office:doc/42", "title": "Budget 2027", "url": "/office/42", "body": "Looks right."}
    data, error = graph(say, {"input": said}, f"-H 'Cookie: {EVA}'")
    assert error is None, error
    topic = data["comment"]["topic"]
    assert topic["category"] == "blog-comments" and topic["ref"] == "office:doc/42", topic
    _, error = graph(say, {"input": {**said, "author": "matus"}}, f"-H 'Cookie: {EVA}'")
    assert error["extensions"]["status"] == 403, error
    _, error = graph(say, {"input": said})
    assert error["extensions"]["status"] == 401, error
    assert [p["author"] for p in comments("office:doc/42")] == ["eva"]

with subtest("pictures"):
    capture("signed-in", who=(USER, PASSWORD))
    capture("signed-in-phone", who=(USER, PASSWORD))
    capture("no-script", who=(USER, PASSWORD))
    capture("visitor")
    capture("write", who=(USER, PASSWORD))

laptop.copy_from_machine("/tmp/screens", "")
