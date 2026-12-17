# The script of nix/tests/assistant-models.nix. The Nix file prepends MODEL
# and CONTEXT (the model a 4 GiB box picks, and its window) and the imports
# below; everything else is here.
import json
import os
import time

PASSWORD = "Correct-Horse-Battery-9"
MAIL = (
    "From: Eva\n"
    "Subject: Lake trip\n\n"
    "Hi Matus, we meet at nine on Saturday at the boathouse. "
    "Please bring the paddles. Eva"
)

box.wait_for_unit("lososd.service")
box.wait_for_unit("ollama.service")
box.wait_for_open_port(11434)
box.wait_for_open_port(8082)

def api(path, token, method="GET", data=None):
    args = f"-X {method} http://127.0.0.1:8082{path} -H 'Authorization: Bearer {token}'"
    if data is not None:
        args += f" -H 'Content-Type: application/json' -d '{json.dumps(data)}'"
    return json.loads(box.succeed(f"curl -sf {args}"))

def ollama_ps():
    return [m["name"] for m in json.loads(box.succeed("curl -sf 127.0.0.1:11434/api/ps"))["models"]]

def loads():
    # One "starting llama-server" line per time Ollama loads a model.
    return int(box.succeed("journalctl -u ollama | grep -c 'starting llama-server' || true").strip())

def samples(since):
    rows = [l.split() for l in box.succeed("cat /run/memory-samples").splitlines()]
    return [(int(a), int(r), int(n)) for t, a, r, n in rows if int(t) >= since]

KVM = os.path.exists("/dev/kvm")

with subtest("the box picks its model by memory, and a pinned name wins"):
    picked = box.succeed("cat /run/losos/ai-model.env")
    for name in ("AI", "ASSISTANT", "BUILDER", "TAG", "REVIEWER"):
        assert f"LOSOS_{name}_MODEL={MODEL}\n" in picked, (name, picked)
    for kib, want in ((3_900_000, "qwen3.5:0.8b"), (7_600_000, "qwen3.5:2b-q4_K_M"), (16_000_000, "qwen3.5:2b-q4_K_M")):
        box.succeed(f"echo 'MemTotal: {kib} kB' > /tmp/meminfo && losos-ai-model /tmp/meminfo /tmp/model.env")
        assert f"LOSOS_AI_MODEL={want}\n" in box.succeed("cat /tmp/model.env"), kib
    env = box.succeed("tr '\\0' '\\n' < /proc/$(systemctl show lososd -p MainPID --value)/environ")
    for name in ("ASSISTANT", "BUILDER", "TAG"):
        assert f"LOSOS_{name}_MODEL={MODEL}" in env, (name, env)

with subtest("every feature gets the one model and the one window"):
    env = box.succeed("systemctl show lososd -p Environment --value")
    for name in ("ASSISTANT", "BUILDER"):
        assert f"LOSOS_{name}_CONTEXT={CONTEXT}" in env, (name, env)
    assert "LOSOS_ASSISTANT_URL=http://127.0.0.1:11434" in env, env
    env = box.succeed("systemctl show ollama -p Environment --value")
    assert "OLLAMA_MAX_LOADED_MODELS=1" in env, env
    assert "OLLAMA_KEEP_ALIVE=1h" in env, env
    assert f"OLLAMA_CONTEXT_LENGTH={CONTEXT}" in env, env
    listed = [m["name"] for m in json.loads(box.succeed("curl -sf 127.0.0.1:11434/api/tags"))["models"]]
    assert listed == [MODEL], listed
    # A failed pick must never keep the box's only way in down.
    requires = box.succeed("systemctl show lososd -p Requires --value")
    assert "losos-ai-model" not in requires, requires
    files = box.succeed("systemctl show lososd -p EnvironmentFiles --value")
    assert "ai-model.env (ignore_errors=yes)" in files, files
    # Nothing about the model leaves the box.
    assert "OLLAMA_NO_CLOUD=1" in env, env
    box.succeed("journalctl -u ollama | grep -q 'Ollama cloud disabled: true'")
    box.fail("journalctl -u ollama | grep -q 'lookup ollama.com'")

with subtest("LosOS Tag asks the box's own Ollama"):
    env = box.succeed("systemctl show lososd -p Environment --value")
    assert "LOSOS_TAG=1" in env, env
    assert "LOSOS_TAG_URL=http://127.0.0.1:11434" in env, env
    for gone in ("LOSOS_TAG_T3_BIN", "LOSOS_TAG_OPENCODE_BIN", "LOSOS_TAG_UNSLOTH_URL"):
        assert gone not in env, env
    after = box.succeed("systemctl show lososd -p After --value")
    assert "ollama.service" in after, after
    show = json.loads(box.succeed(
        f"curl -sf 127.0.0.1:11434/api/show -d '{json.dumps({"model": MODEL})}'"
    ))
    assert "tools" in show.get("capabilities", []), show.get("capabilities")

with subtest("claim the box"):
    out = box.succeed(
        "curl -sf -X POST http://127.0.0.1:8082/api/setup/claim -H 'Host: mattbox.local'"
        f" -H 'Content-Type: application/json' -d '{json.dumps({"name": "matus", "password": PASSWORD})}'"
    )
    token = json.loads(out)["token"]
    box.wait_for_unit("losos-cloud.service")
    info = api("/api/assistant", token)
    assert info["available"] and info["ready"] and info["model"] == MODEL, info

box.systemctl("start memory-sampler.service")

with subtest("Ask AI answers a question about a message, reasoning first"):
    start = int(time.time())
    ask = api("/api/assistant/asks", token, method="POST", data={
        "question": "In one sentence: when and where do they meet?",
        "sources": [{"title": "Lake trip", "text": MAIL}],
        "lang": "en",
    })
    if KVM:
        deadline = time.time() + 3600
        while (state := api(f"/api/assistant/asks/{ask['id']}", token))["state"] not in ("done", "failed"):
            assert time.time() < deadline, state
            time.sleep(10)
        took = int(time.time()) - start
        print("Ask AI:", state, "in", took, "s")
        assert state["state"] == "done", state
        assert len(state["answer"].strip()) > 10, state
        # The real model, asked to reason, does not loop: the guard had
        # nothing to cut, and the reasoning stayed within its bound.
        assert state.get("repeated") is not True, state
    else:
        # Emulated without KVM, the model reads the prompt at well under
        # a token a second, so the answer would outlast the plugin's own
        # half-hour limit. What is checked here instead: the ask reaches
        # the one model, it loads once, and the box holds it while it works.
        box.wait_until_succeeds(
            f"curl -sf 127.0.0.1:11434/api/ps | grep -q '{MODEL}'", timeout=1800
        )
        time.sleep(120)
        took = None
        print("Ask AI: no KVM, the model was loaded and working; the answer is not waited for")
    assert ollama_ps() == [MODEL], ollama_ps()
    asked = samples(start)
    loaded = loads()
    assert loaded == 1, loaded

with subtest("a Build with AI request does not load the model again"):
  if not KVM:
    # The runner is still reading Ask AI's prompt and takes one request
    # at a time; a second answer would wait for the first.
    print("Build with AI: no KVM, skipped")
    built = []
  else:
    start = int(time.time())
    body = {
        "model": MODEL,
        "stream": False,
        "think": False,
        "messages": [{"role": "user", "content": "Write an HTML comment that says hello."}],
        "options": {"num_ctx": int(CONTEXT), "num_predict": 24},
    }
    box.succeed(
        f"curl -sf --max-time 3600 127.0.0.1:11434/api/chat -d '{json.dumps(body)}' > /tmp/build.json"
    )
    answer = json.loads(box.succeed("cat /tmp/build.json"))
    print("Build:", answer)
    assert answer["message"]["content"].strip(), answer
    assert not answer["message"].get("thinking"), answer
    assert ollama_ps() == [MODEL], ollama_ps()
    assert loads() == loaded, (loads(), loaded)
    built = samples(start)

with subtest("the model fits in 4 GiB beside the box's services"):
    box.systemctl("stop memory-sampler.service")
    rows = asked + built
    assert max(n for _, _, n in rows) <= 1, "two runners were in memory at once"
    box.fail("journalctl -k | grep -iE 'out of memory|oom-kill'")
    report = {
        "memoryMiB": 4096,
        "cores": 2,
        "model": MODEL,
        "askSeconds": took,
        "peakRssMiB": max(r for _, r, _ in rows) // 1024,
        "leastAvailableMiB": min(a for a, _, _ in rows) // 1024,
    }
    print(json.dumps(report, indent=2))
    assert report["leastAvailableMiB"] >= 256, report
    box.succeed(f"echo '{json.dumps(report)}' > /tmp/memory.json")
    box.copy_from_machine("/tmp/memory.json")
