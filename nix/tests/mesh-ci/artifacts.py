with subtest("an artifact goes to a later job and stays on the box that started the run"):
    assert "the artifact came down" in logs["use"], logs["use"]
    kept = [(a["name"], a["job"]) for a in run["artifacts"]]
    recipe_job = next(j["id"] for j in run["jobs"] if j["name"] == "recipe")
    nix_job = next(j["id"] for j in run["jobs"] if j["name"] == "nix")
    assert sorted(kept) == [("hello", nix_job), ("recipe", recipe_job)], run["artifacts"]
    assert "nix built it" in logs["nix"], logs["nix"]
    boxa.succeed(
        "curl -fsS -H \"Authorization: Bearer $(" + ADMIN_TOKEN + ")\""
        f" -o /tmp/recipe.tar.gz '127.0.0.1:8082/api/ci/runs/{site_run}/artifacts/recipe'"
        " && tar -tzf /tmp/recipe.tar.gz | grep -x note.txt"
        " && tar -tzf /tmp/recipe.tar.gz | grep -q '[.]cpkg$'"
    )
    boxa.succeed(
        "curl -fsS -H \"Authorization: Bearer $(" + ADMIN_TOKEN + ")\""
        f" '127.0.0.1:8082/api/ci/runs/{site_run}/artifacts/hello'"
        " | tar -xzO hello.txt | grep -x 'built by nix'"
    )
    edge.succeed("test -z \"$(find /var/lib/losos-registrar/ci -path '*artifacts*' -type f)\"")
