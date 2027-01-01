# A Store service repaired from its project's own Compose file, before any
# model is asked. PROJECT is false on a box from before that.
with subtest("a Store service that misses a setting does not start"):
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    box.succeed(f"{DOCKER} load < /etc/losos-test/money.tar.gz")
    while api("GET", "/api/store/services")["refreshing"]:
        time.sleep(2)
    install("service:dockerhub:ihatemoney:ihatemoney")
    until("IHateMoney failing", lambda: state("IHateMoney") == "failed")
    money = next(row for row in api("GET", "/api/services")["services"] if row["name"] == "IHateMoney")
    api("POST", "/api/repairs", {"kind": "service", "id": money["id"]})
    attempt = until("the repair of IHateMoney", lambda: ended("IHateMoney"))

if PROJECT:
    with subtest("its project's file repairs it, and no model is asked"):
        github = "https://github.com/spiral-project/ihatemoney/blob/HEAD/docker-compose.yml"
        assert (attempt["code"], attempt["sources"]) == ("projectFile", [github]), attempt
        assert state("IHateMoney") == "running"
        assert asked() == [], asked()

    with subtest("the file that reaches for Docker was read and left alone"):
        assert pages()[0] == "hub.docker.com/v2/repositories/ihatemoney/ihatemoney/", pages()
        own = api("GET", f"/api/store/installed/{money['id']}/compose")
        assert own["own"] and own["compose"].startswith(f"# From {github}\n"), own
        for left_out in ["docker.sock", "tralala", "/path/to", "PUID"]:
            assert left_out not in own["compose"], (left_out, own["compose"])
        assert "SESSION_COOKIE_SECURE: 'False'" in own["compose"], own["compose"]
        assert "sqlite:////database/ihatemoney.db" in own["compose"], own["compose"]

    with subtest("its page opens from the LAN"):
        page = f"http://{BOX}:{money['frontPort']}/"
        laptop.wait_until_succeeds(f"curl -fs {page} | grep -q 'on this box'", timeout=600)

capture("project")
