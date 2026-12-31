# nixos-test-vms config for LosOS Tag answering an ask with the box's own
# tools: the one loop every ask takes (backend/src/tag/queue.rs `turn`).
#
# The box runs lososd with the tag on and LosOS Chat off, over a stand-in
# for Ollama (nix/tests/tag-ask/model-stand-in.py): the VM cannot pull a
# model, and a real one under TCG would take longer than the test. The
# stand-in asks for two tools and then answers with what one of them
# returned, so the test proves that
#
#   * an ask runs with Chat off (a page's or a call's ask has no room);
#   * the request offers the box's tools and asks for a short think;
#   * the box runs the tools and hands their results back to the model;
#   * a question about the box comes with the handbook's parts, and one the
#     handbook says nothing about does not;
#   * the answer the ask ends with is the model's second round, and a
#     call agent's `voice` ask takes the same loop.
{ pkgs }:

let
  model = "qwen3.5:0.8b";
  standIn = pkgs.writeShellScript "tag-model-stand-in" ''
    exec ${pkgs.python3}/bin/python3 ${./tag-ask/model-stand-in.py} 11434 ${model}
  '';
in
pkgs.testers.nixosTest {
  name = "losos-tag-ask";

  nodes.box =
    { pkgs, ... }:
    let
      lososPkgs = import ../packages.nix { inherit pkgs; };
    in
    {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
      ];

      losos.backend.package = lososPkgs.losos-ctl;

      # What modules/tag.nix sets, pointed at the stand-in.
      systemd.services.lososd.environment = {
        LOSOS_TAG = "1";
        LOSOS_TAG_MODEL = model;
        LOSOS_TAG_URL = "http://127.0.0.1:11434";
        LOSOS_HANDBOOK_PASSAGES = "${lososPkgs.losos-handbook}/passages";
      };
      systemd.services.tag-model-stand-in = {
        wantedBy = [ "multi-user.target" ];
        before = [ "lososd.service" ];
        serviceConfig = {
          ExecStart = standIn;
          DynamicUser = true;
          StateDirectory = "tag-stand-in";
        };
      };
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };

  testScript = ''
    import json
    import time

    API = "http://127.0.0.1:8082"
    LOG = "/var/lib/tag-stand-in/requests.jsonl"

    box.wait_for_unit("tag-model-stand-in.service")
    box.wait_for_open_port(11434)
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
    TOKEN = box.succeed(
        "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"
    ).strip()

    def call(method, path, body=None):
        args = f"-s -X {method} -H 'Authorization: Bearer {TOKEN}' '{API}{path}'"
        if body is not None:
            box.succeed(f"cat > /tmp/body.json <<'EOF'\n{json.dumps(body)}\nEOF")
            args += " -H 'Content-Type: application/json' --data-binary @/tmp/body.json"
        return json.loads(box.succeed(f"curl {args}"))

    def ask(body):
        made = call("POST", "/api/tag/ask", body)
        assert made.get("id"), made
        deadline = time.monotonic() + 600
        while time.monotonic() < deadline:
            seen = call("GET", f"/api/tag/asks/{made['id']}")
            if seen.get("state") in ("done", "failed"):
                return seen
            time.sleep(1)
        raise AssertionError(f"the ask never finished: {seen}")

    def requests():
        return [json.loads(line) for line in box.succeed(f"cat {LOG}").splitlines() if line]

    with subtest("an ask with Chat off runs the box's tools and answers"):
        seen = ask({"question": "Who answers here, and what do my files say about the lake?"})
        assert seen["state"] == "done", seen
        assert seen["answer"].startswith("From the box:"), seen
        # tag_config's own words, which only the box could have given the model.
        assert "losos-tag" in seen["answer"], seen

    with subtest("the model was offered the tools, asked to think briefly, and given their results"):
        sent = requests()
        assert len(sent) == 2, [len(sent), sent]
        first, second = sent
        assert first["model"] == "${model}", first["model"]
        assert first["stream"] is True
        assert first.get("reasoning_effort") == "low", first.get("reasoning_effort")
        offered = {t["function"]["name"] for t in first.get("tools", [])}
        assert {"losos_search", "tag_config"} <= offered, offered
        tools = [m for m in second["messages"] if m.get("role") == "tool"]
        assert len(tools) == 2, second["messages"]
        assert any("losos-tag" in (m.get("content") or "") for m in tools), tools

    with subtest("a call agent's voice ask takes the same loop"):
        seen = ask({"question": "Who answers in this call?", "voice": True})
        assert seen["state"] == "done", seen
        assert "losos-tag" in seen["answer"], seen
        assert len(requests()) == 4

    with subtest("a question about the box comes with the handbook's parts"):
        # What the files say about a lake is no question about the box. (Who
        # answers in a call is one: the page on calls says it.)
        assert "LosOS handbook" not in json.dumps(requests()[0]["messages"]), requests()[0]
        seen = ask({"question": "How do I back up my box?"})
        assert seen["state"] == "done", seen
        told = json.dumps(requests()[4]["messages"])
        assert "LosOS handbook" in told and "recovery code" in told, told
        assert requests()[4].get("temperature") == 0.2, requests()[4]
  '';
}
