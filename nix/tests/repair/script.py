# Repairs by OpenCode's models, after project.py.
with subtest("an app that misses a setting does not start"):
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    for image in ["notes", "wiki"]:
        box.succeed(f"{DOCKER} load < /etc/losos-test/{image}.tar.gz")
    install_app("notes", "Notes", NOTES)
    until("Notes failing", lambda: state("Notes") == "failed")

capture("broken")
capture("settings")

if AFTER:
    with subtest("the button repairs it, with the second model"):
        capture("press")
        notes = until("the repair of Notes", lambda: ended("Notes"))
        assert (notes["code"], notes["byHand"]) == ("repaired", True), notes
        assert notes["model"] == "hy4-flash-free", notes
        assert [change["name"] for change in notes["changes"]] == ["SITE_ROOT"], notes
        assert state("Notes") == "running"
        resting = [model["id"] for model in api("GET", "/api/repairs")["models"] if model["until"]]
        assert resting == ["deepseek-v4.1-flash-free"], resting

    with subtest("its file is the owner's own, with one line more"):
        text = box.succeed(f"cat {SOURCE.format('notes')}")
        for part in ["# Mine, by hand.", "# built last week", SECRET, 'SITE_ROOT: "/site"']:
            assert part in text, (part, text)

    with subtest("nothing private was sent"):
        questions = asked()
        assert [one["model"] for one in questions] == ["deepseek-v4.1-flash-free", "hy4-flash-free"]
        for question in questions:
            text = json.dumps(question)
            assert "SITE_ROOT is not set" in text, text
            for private in [SECRET, "home.example", "mattbox", "Notes on", "192.168."]:
                assert private not in text, (private, text)
            tools = {tool["function"]["name"] for tool in question.get("tools", [])}
            assert tools <= {"webfetch", "websearch"}, tools

    with subtest("the container's user reaches neither the box nor the LAN"):
        curl = "curl -sk --max-time 10 -o /dev/null"
        user = "setpriv --reuid=8010 --regid=8010 --clear-groups"
        box.succeed(f"{user} {curl} https://opencode.ai/")
        lan = internet.succeed("ip -4 -o addr show eth1 | grep -o '192.168.1.[0-9]*/' | tr -d /").strip()
        box.succeed(f"{curl} https://{lan}/")
        for address in [f"https://{lan}/", f"https://{BOX}/", "http://127.0.0.1:8082/api/health", "http://198.51.100.1/"]:
            box.fail(f"{user} {curl} {address}")
        assert box.succeed("ls -A /run/losos-repair").strip() == "", "a prompt was left behind"

    with subtest("a private image never reaches OpenCode, and no one has to press anything"):
        before = len(asked())
        looked = len(pages())
        restart("LOSOS_REPAIR_AUTOMATIC=1")
        install_app("vault", "Vault", VAULT)
        vault = until("the look at Vault", lambda: ended("Vault"), 60)
        assert (vault["state"], vault["code"], vault["byHand"]) == ("refused", "needsAccount", False), vault
        assert vault["image"] == "ghcr.io/example/vault" and vault["model"] == "", vault
        assert len(asked()) == before
        assert len(pages()) == looked, pages()

    with subtest("a change that does not help is taken back"):
        install_app("wiki", "Wiki", WIKI)
        # Its project's file first, then, with nobody asking, a model.
        until("the file of Wiki's project", lambda: ended("Wiki", "projectNoHelp"), 60)
        wiki = until("the repair of Wiki", lambda: ended("Wiki", "noHelp"), 60)
        assert wiki["changes"][0]["name"] == "WIKI_MODE", wiki
        until("the old file", lambda: box.succeed(f"cat {SOURCE.format('wiki')}") == WIKI, 5)

    with subtest("a person's edit during a repair stays"):
        mine = "# By hand.\n" + WIKI
        body = json.dumps({"release": "wiki", "title": "Wiki", "compose": mine})
        box.succeed(f"cat > /tmp/mine.json <<'END'\n{body}\nEND")
        before = ended("Wiki")["at"]
        post = f"curl -sf -X POST -H 'Authorization: Bearer {TOKEN}' http://127.0.0.1:8082/api"
        # Refused while the old file is being started again.
        box.wait_until_succeeds(f"""{post}/repairs -d '{{"kind":"app","id":"wiki"}}'""", timeout=900)
        box.wait_until_succeeds(f"grep WIKI_MODE {SOURCE.format('wiki')}", timeout=600)
        # Refused while the change is being started.
        box.wait_until_succeeds(f"{post}/apps/compose -d @/tmp/mine.json", timeout=600)
        until("the second repair of Wiki", lambda: (ended("Wiki") or {"at": 0})["at"] > before, 30)
        assert box.succeed(f"cat {SOURCE.format('wiki')}") == mine
        assert not api("GET", "/api/repairs")["running"]

    for plan in ["history", "phone"]:
        capture(plan)

    with subtest("with AI off nothing of it is left"):
        flags = "systemctl show lososd -p Environment"
        assert "LOSOS_AI_REPAIR=1" in box.succeed(flags)
        restart("LOSOS_AI_DISABLE=1")
        assert not api("GET", "/api/repairs")["enabled"]
        code = box.succeed(
            "curl -s -o /dev/null -w '%{http_code}' -X POST http://127.0.0.1:8082/api/repairs "
            f"-H 'Authorization: Bearer {TOKEN}' -d '{{\"kind\":\"app\",\"id\":\"wiki\"}}'"
        )
        assert code == "409", code
