# nixos-test-vms config for LosOS Forum and the blogs (modules/forum.nix,
# backend/src/forum/).
#
# A box with the real lososd, nginx, LosOS Login, losos-forum and the built
# admin UI; a laptop on the LAN with a browser; and `social`, a tiny
# fediverse server (forum-social.py) with one account, @zoe@social.test,
# whose certificate the box trusts through the test's own CA. What is
# asserted:
#
#   * the service is its own user on a socket only nginx's group opens, and
#     the sidebar lists Forum and Blogs;
#   * a visitor reads the Forum and the blogs, and is sent to LosOS Login to
#     write; a signed-in person starts a topic, replies and talks in a
#     channel, and a channel hands out only newer messages;
#   * a form another site sends is refused, and headers a client sends
#     naming a person are not believed;
#   * behind a local gateway (secondaryPath) or with no edge the pages stay
#     readable, say why, and every write answers 409 with the reason;
#   * a blog post is MDX, found by WebFinger as acct:matus@mattbox.test and
#     drawn as an ActivityPub actor;
#   * zoe follows with a signed Follow, a request signed by another key is
#     refused, the box answers with a signed Accept and sends the next post
#     to zoe's inbox signed with matus's key, zoe's reply lands under the
#     post as a comment (its script gone) and her Delete takes it away;
#   * the comment contract other apps use (/api/forum/comments);
#   * the pictures, with and without JavaScript, on a desktop and a phone.
{ pkgs }:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;

  user = "matus";
  password = "Correct-Horse-Battery-9";
  gateDir = "/run/losos-test-gate";
  publicNames = "/var/lib/losos-test/domains.json";

  # The test's CA and social.test's certificate under it.
  certs = pkgs.runCommand "forum-test-certs" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir -p $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=LosOS forum test CA" \
      -keyout $out/ca.key -out $out/ca.pem
    openssl req -newkey rsa:2048 -nodes -subj "/CN=social.test" \
      -keyout $out/social.key -out social.csr
    printf 'subjectAltName=DNS:social.test\n' > ext
    openssl x509 -req -in social.csr -CA $out/ca.pem -CAkey $out/ca.key -CAcreateserial \
      -days 3650 -extfile ext -out $out/social.pem
  '';

  python = pkgs.python3.withPackages (ps: [ ps.cryptography ]);
  social = pkgs.writeShellScriptBin "forum-social" ''
    exec ${python}/bin/python3 ${./forum-social.py} "$@"
  '';

  plan =
    name: attrs:
    pkgs.writeText "plan-${name}.json" (
      builtins.toJSON (
        {
          width = 1280;
          height = 800;
        }
        // attrs
      )
    );
  phone = {
    width = 390;
    height = 844;
    colorScheme = "dark";
  };
  forumPage = name: path: selector: {
    inherit name path;
    waitFor = {
      inherit selector;
    };
  };
  pages = [
    (forumPage "forum" "/forum/" "[data-forum=index]")
    (forumPage "latest" "/forum/latest" "[data-forum=latest]")
    (forumPage "category" "/forum/c/general" "[data-forum=category]")
    (forumPage "topic" "/forum/t/1" "[data-forum=topic]")
    (forumPage "channel" "/forum/c/lounge" "[data-message]")
    (forumPage "blogs" "/blog/" "[data-forum=blogs]")
    (forumPage "blog" "/blog/matus" "[data-forum=blog]")
    (forumPage "post" "/blog/matus/hello-fediverse" "[data-forum=article]")
  ];
  plans = {
    signed-in = plan "signed-in" { shots = pages; };
    signed-in-phone = plan "signed-in-phone" (phone // { shots = pages; });
    no-script = plan "no-script" {
      script = false;
      shots = pages;
    };
    visitor = plan "visitor" {
      shots = [
        (forumPage "visitor-forum" "/forum/" "[data-forum-sign-in]")
        (forumPage "visitor-post" "/blog/matus/hello-fediverse" "[data-forum=article]")
      ];
    };
    closed = plan "closed" {
      shots = [
        (forumPage "closed-forum" "/forum/" "[data-forum-closed]")
        (forumPage "closed-topic" "/forum/t/1" "[data-forum-closed]")
      ];
    };
    write = plan "write" {
      shots = [ (forumPage "write" "/blog/matus/new" "[data-forum=editor]") ];
    };
  };
in

pkgs.testers.nixosTest {
  name = "losos-forum";

  nodes = {
    box =
      { ... }:
      {
        imports = map (m: ../../modules/${m}.nix) [
          "options"
          "containers"
          "tls"
          "daemon"
          "identity"
          "config-repo"
          "forum"
        ];
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          git.enable = false;
        };
        lososInternal.forum = {
          inherit gateDir publicNames;
          privateNetwork = true;
        };
        security.pki.certificateFiles = [ "${certs}/ca.pem" ];
        networking.hosts."192.168.1.3" = [ "social.test" ];
        environment.systemPackages = [ pkgs.sqlite ];
        virtualisation = {
          memorySize = 1536;
          cores = 2;
          vlans = [ 1 ];
        };
      };

    laptop =
      { ... }:
      {
        imports = [ screens.browser ];
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        environment.etc = lib.mapAttrs' (
          name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
        ) plans;
        virtualisation.vlans = [ 1 ];
      };

    social = _: {
      environment.systemPackages = [ social ];
      networking.hosts."192.168.1.1" = [ "mattbox.test" ];
      networking.firewall.allowedTCPPorts = [ 443 ];
      systemd.services.forum-social = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = "${social}/bin/forum-social serve /var/lib/social ${certs}/social.pem ${certs}/social.key";
          StateDirectory = "social";
        };
      };
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = ''
    import json
    import re
    import shlex

    BOX = "192.168.1.1"
    PASSWORD = "${password}"
    SOCKET = "/run/losos-forum/http.sock"
    GATE = "${gateDir}"

    start_all()
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("nginx.service")
    box.wait_for_open_port(443)
    laptop.wait_for_unit("multi-user.target")
    social.wait_for_unit("forum-social.service")
    social.wait_for_open_port(443)

    def curl(args):
        return laptop.succeed(f"curl -sk {args}")

    def call(path, extra=""):
        out = curl(f"-w '\\n%{{http_code}}' {extra} 'https://{BOX}{path}'")
        body, code = out.rsplit("\n", 1)
        return int(code), body

    def sign_in(name, password):
        body = json.dumps({"username": name, "password": password})
        head = curl(
            f"-D - -o /dev/null https://{BOX}/auth/api/firstfactor "
            f"-H 'Content-Type: application/json' -d '{body}'"
        )
        m = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        assert m, f"no session cookie for {name}: {head}"
        return m.group(1)

    def gate(tier):
        if tier is None:
            box.succeed(f"mkdir -p {GATE} && rm -f {GATE}/edge-path.env && touch {GATE}/edge-none")
        else:
            box.succeed(
                f"mkdir -p {GATE} && rm -f {GATE}/edge-none && "
                f"printf 'LOSOS_EDGE_PATH_URL=https://edge.test\\nLOSOS_EDGE_PATH_TIER={tier}\\n' > {GATE}/edge-path.env"
            )

    def form(path, cookie, fields, extra=""):
        data = " ".join(f"--data-urlencode {shlex.quote(k + '=' + v)}" for k, v in fields.items())
        out = curl(
            f"-o /dev/null -w '%{{http_code}} %{{redirect_url}}' -H 'Cookie: {cookie}' "
            f"{extra} {data} 'https://{BOX}{path}'"
        )
        code, _, to = out.partition(" ")
        return int(code), to

    def capture(plan, who=None):
        sign = f"--user {who[0]} --password '{who[1]}'" if who else ""
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
            f"--out /tmp/screens/{plan} {sign}",
            timeout=2400,
        )
        seen = json.loads(laptop.succeed(f"cat /tmp/screens/{plan}/report.json"))
        for page in seen:
            assert page["pageWidth"] <= page["width"], f"{plan}: a page scrolls sideways: {page}"
            assert page["csp"] == [], f"{plan}: the policy refused something: {page}"

    def deliveries():
        return sorted(social.succeed("ls /var/lib/social/inbox").split())

    def delivered(kind):
        for name in deliveries():
            out = social.succeed(f"forum-social check /var/lib/social/inbox/{name}")
            activity = json.loads(out)
            if activity["type"] == kind:
                return activity
        return None

    gate("tertiary")
    box.succeed("mkdir -p /var/lib/losos-test && echo '[\"mattbox.test\"]' > ${publicNames}")

    with subtest("claim the box, and a second person"):
        claim = json.dumps({"name": "${user}", "password": PASSWORD})
        code, body = call("/api/setup/claim", f"-X POST -H 'Content-Type: application/json' -d '{claim}'")
        assert code == 200, (code, body)
        box.wait_for_unit("authelia-losos.service")
        box.systemctl("start losos-identity-setup.service")
        box.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
        box.wait_until_succeeds("systemctl is-active authelia-losos.service")
        box.wait_for_open_port(9091)
        MATUS = sign_in("${user}", PASSWORD)
        eva = json.dumps({
            "name": "eva", "displayName": "Eva Nová", "email": "eva@mattbox.local",
            "password": "Eva-Long-Password-3", "groups": [],
        })
        code, body = call(
            "/api/people",
            f"-X POST -H 'Cookie: {MATUS}' -H 'Content-Type: application/json' -d '{eva}'",
        )
        assert code == 200, (code, body)
        box.wait_until_succeeds("grep -q eva /var/lib/losos-identity/users.yml")
        EVA = None
        for _ in range(30):
            try:
                EVA = sign_in("eva", "Eva-Long-Password-3")
                break
            except AssertionError:
                box.sleep(2)
        assert EVA, "eva cannot sign in"

    with subtest("the service is its own user on a socket only nginx's group opens"):
        box.wait_for_unit("losos-forum.service")
        box.wait_for_file(SOCKET)
        assert box.succeed("systemctl show -p User --value losos-forum.service").strip() == "losos-forum"
        assert box.succeed(f"stat -c '%a %U %G' {SOCKET}").strip() == "660 losos-forum losos-forum"
        assert "losos-forum" in box.succeed("id -nG nginx").split()
        box.fail(f"runuser -u nobody -- curl -sf --unix-socket {SOCKET} http://forum/health")
        box.succeed(f"curl -sf --unix-socket {SOCKET} http://forum/health")
        code, body = call("/api/me", f"-H 'Cookie: {MATUS}'")
        shared = json.loads(body)["shared"]
        assert "forum" in shared and "blog" in shared, shared
        # The page draws lososd's own sidebar for a person of the box: the
        # firewall lets the Forum's user reach the API (modules/daemon.nix).
        code, page = call("/forum/", f"-H 'Cookie: {MATUS}'")
        assert code == 200 and "settings/users" in page, page[:4000]
        box.fail("journalctl -u losos-forum.service | grep -q 'lososd did not say'")

    with subtest("a visitor reads, and is sent to LosOS Login to write"):
        code, page = call("/forum/")
        assert code == 200 and 'data-forum="index"' in page, (code, page[:500])
        assert "data-forum-sign-in" in page, page[:2000]
        assert "General" in page and "Lounge" in page, page[:4000]
        out = curl(f"-o /dev/null -w '%{{http_code}} %{{redirect_url}}' -d 'title=x&body=y' https://{BOX}/forum/c/general/topics")
        assert out.startswith("303 ") and "/auth/" in out, out
        # Headers naming a person are nginx's to set.
        code, page = call("/forum/", "-H 'X-Losos-Forum-User: matus' -H 'X-Losos-Forum-Groups: losos-admins'")
        assert "data-forum-sign-in" in page, page[:2000]
        code, body = call("/api/forum/status", "-H 'X-Losos-Forum-User: matus'")
        assert json.loads(body)["me"] is None, body

    with subtest("people start topics, reply and talk in a channel"):
        code, to = form("/forum/c/general/topics", MATUS, {
            "title": "Welcome to the box",
            "body": "This is **our** forum. Say hello below.",
        })
        assert code == 303 and "/forum/t/1" in to, (code, to)
        code, to = form("/forum/t/1/replies", EVA, {"body": "Hello from Eva!"})
        assert code == 303, (code, to)
        code, to = form("/forum/c/general/topics", EVA, {
            "title": "Printer on the LAN", "body": "Does anyone share one?",
        })
        assert code == 303, (code, to)
        for who, text in [(MATUS, "Morning, everyone."), (EVA, "Coffee is on."), (MATUS, "Thanks!")]:
            code, _ = form("/forum/c/lounge/messages", who, {"body": text})
            assert code == 303, code
        code, page = call("/forum/t/1")
        assert code == 200 and "<strong>our</strong>" in page and "Hello from Eva!" in page, page[:3000]
        code, page = call("/forum/latest")
        assert "Printer on the LAN" in page and "Welcome to the box" in page
        code, body = call("/api/forum/c/lounge")
        code, frag = call("/forum/c/lounge/messages?after=0")
        ids = re.findall(r'data-message="(\d+)"', frag)
        assert len(ids) == 3, frag
        code, frag = call(f"/forum/c/lounge/messages?after={ids[0]}")
        assert re.findall(r'data-message="(\d+)"', frag) == ids[1:], frag
        # Only an administrator announces.
        code, to = form("/forum/c/announcements/topics", EVA, {"title": "x", "body": "y"})
        assert "failed=" in to, to

    with subtest("a form from another site is refused"):
        for extra in ["-H 'Sec-Fetch-Site: cross-site'", "-H 'Origin: https://evil.example'"]:
            code, _ = form("/forum/t/1/replies", MATUS, {"body": "forged"}, extra)
            assert code == 403, (extra, code)
        assert "forged" not in call("/forum/t/1")[1]

    with subtest("behind a local gateway, or with no edge, the Forum is read-only"):
        for tier, reason in [("secondary", "secondaryPath"), (None, "noEdge")]:
            gate(tier)
            code, page = call("/forum/t/1", f"-H 'Cookie: {MATUS}'")
            assert code == 200 and "data-forum-closed" in page, page[:3000]
            assert 'name="body"' not in page, "a reply form is still shown"
            code, body = call(
                "/api/forum/topics",
                f"-H 'Cookie: {MATUS}' -H 'Content-Type: application/json' "
                "-d '{\"category\":\"general\",\"title\":\"x\",\"body\":\"y\"}'",
            )
            assert code == 409 and json.loads(body)["reason"] == reason, (code, body)
            code, _ = form("/forum/t/1/replies", MATUS, {"body": "while closed"})
            assert code == 409, code
            code, _ = call("/.well-known/webfinger?resource=acct:matus@mattbox.test")
            assert code == 404, code
        capture("closed", who=("${user}", PASSWORD))
        gate("tertiary")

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
        status = box.succeed(f"curl -s --unix-socket {SOCKET} http://forum/api/forum/status")
        assert json.loads(status)["federating"], status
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
        assert box.succeed("sqlite3 /var/lib/losos-forum/forum.sqlite 'SELECT COUNT(*) FROM followers'").strip() == "0"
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
        code, body = call("/api/forum/comments?ref=blog:matus/hello-fediverse")
        posts = json.loads(body)["posts"]
        assert [p["author"] for p in posts] == ["@zoe@social.test"], posts
        # Eva comments from the page's own form too.
        code, _ = form("/blog/matus/hello-fediverse/comments", EVA, {"body": "Welcome to the blogs."})
        assert code == 303, code
        posts = json.loads(call("/api/forum/comments?ref=blog:matus/hello-fediverse")[1])["posts"]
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
        posts = json.loads(call("/api/forum/comments?ref=blog:matus/hello-fediverse")[1])["posts"]
        assert [p["author"] for p in posts] == ["eva"], posts

        # Put zoe's comment back for the pictures.
        reply["id"] = "https://social.test/activities/9"
        reply["object"]["id"] = "https://social.test/notes/9"
        reply["object"]["content"] = "<p>Congratulations on the new blog!</p>"
        social.succeed(f"echo {shlex.quote(json.dumps(reply))} > /tmp/reply.json")
        out = social.succeed("forum-social send https://mattbox.test/blog/matus/inbox /tmp/reply.json /var/lib/social").strip()
        assert out == "202", out

    with subtest("the comment contract other apps use"):
        body = json.dumps({"ref": "office:doc/42", "title": "Budget 2027", "url": "/office/42", "body": "Looks right."})
        code, out = call("/api/forum/comments", f"-H 'Cookie: {EVA}' -H 'Content-Type: application/json' -d '{body}'")
        assert code == 200, (code, out)
        topic = json.loads(out)["topic"]
        assert topic["category"] == "blog-comments" and topic["ref"] == "office:doc/42", topic
        body = json.dumps({"ref": "office:doc/42", "title": "Budget 2027", "body": "x", "author": "matus"})
        code, _ = call("/api/forum/comments", f"-H 'Cookie: {EVA}' -H 'Content-Type: application/json' -d '{body}'")
        assert code == 403, code
        code, _ = call("/api/forum/comments", "-H 'Content-Type: application/json' -d '{}'")
        assert code in (400, 401), code

    with subtest("pictures"):
        capture("signed-in", who=("${user}", PASSWORD))
        capture("signed-in-phone", who=("${user}", PASSWORD))
        capture("no-script", who=("${user}", PASSWORD))
        capture("visitor")
        capture("write", who=("${user}", PASSWORD))

    laptop.copy_from_machine("/tmp/screens", "")
  '';
}
