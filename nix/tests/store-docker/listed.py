# Part of nix/tests/store-docker.nix's test script.
with subtest("a service of the list keeps its data and its own value"):
    box.succeed(f"install -m 0644 @record@ {installed}/svc-list.json")
    deployed("store-svc-list")
    seen = "curl -fs http://127.0.0.1:13100/seen"
    made = box.wait_until_succeeds(seen, timeout=300).split()
    assert len(made) == 1 and len(made[0]) == 64, made
    old = one("store-svc-list")
    box.succeed(f"{docker} restart {old}")
    again = box.wait_until_succeeds(f"{seen} | grep -c . | grep -qx 2 && {seen}", timeout=600).split()
    assert again == made * 2, again
