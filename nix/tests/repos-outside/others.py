
def came_over(name):
    def over(_):
        state = forge("repo", repos_at(f"notshared/{name}"), owner)["importing"]
        assert state is None or state["phase"] != "failed", state
        return state is None

    retry(over)

with subtest("a group of GitLab shows what it has, and the chosen project comes over"):
    forge("repoEdit", {**repos_at("notshared/garden"), "input": {"name": "hub-garden"}}, owner)
    group = {"address": "https://gitlab.com/octo", "token": "glpat_only_for_the_garden"}
    found = forge("repoImportFind", {"input": group}, owner)
    assert found["profile"] and [one["name"] for one in found["repos"]] == ["garden"], found
    started = forge("repoImportMany", {"input": {**group, "names": ["garden"], "visibility": "public"}}, owner)
    assert started["repos"][0]["visibility"] == "private" and started["left"] == [], started
    came_over("garden")
    # One issue, numbered up to 4, so merge requests start after 10.
    pull = forge("pull", {**repos_at("notshared/garden"), "number": 11}, owner)
    assert pull["title"] == "Water less" and pull["user"]["login"] == "octocat@gitlab", pull
    box.fail("grep -rq glpat_only_for_the_garden /var/lib/losos-repos")
    assert forge("repoDelete", repos_at("notshared/garden"), owner) is True
    forge("repoEdit", {**repos_at("notshared/hub-garden"), "input": {"name": "garden"}}, owner)

with subtest("a Git server with no API hands over its code"):
    forge("repoImport", {"input": {"address": "https://git.example/garden.git", "name": "plain"}}, owner)
    came_over("plain")
    box.succeed("git -c safe.directory='*' -C /var/lib/losos-repos/repositories/notshared/plain.git cat-file -e main:README.md")
    assert forge("repoDelete", repos_at("notshared/plain"), owner) is True

with subtest("a server of the box's own network is out of reach"):
    code, said = repos_ask(box, "repoImportFind", {"input": {"address": "https://inside.example/garden.git"}}, token=owner)
    assert code != 200 and "did not answer" in str(said), (code, said)

