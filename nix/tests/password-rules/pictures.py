# nix/tests/password-rules.nix, first part: taking pictures of the box.
import json
import os
import shlex
import subprocess

BASE = "https://mattbox.local"
PROXY = "socks5://127.0.0.1:1080"
PASSWORD = "Correct-Horse-Battery-9"
EVA_PASSWORD = "Eva-Long-Password-3"
LOOKS = [
    {"suffix": "light", "width": 1280, "height": 900, "colorScheme": "light", "dpr": 2, "hideCaret": True},
    {"suffix": "dark-phone", "width": 390, "height": 844, "colorScheme": "dark", "dpr": 2, "hideCaret": True},
]
SEEN = {"losos-tour": "seen", "losos-tour:matus": "seen", "losos-tour:eva": "seen"}

def at(testid):
    return {"selector": f"[data-testid={testid}]"}

def shot(name, path, ready, steps):
    return {"name": name, "path": path, "live": True, "settle": 2500, "storage": SEEN,
            "waitFor": at(ready), "steps": steps}

def capture(out, shots, who=None):
    folder = os.path.join(laptop.out_dir, out)
    os.makedirs(folder, exist_ok=True)
    plan = os.path.join(folder, "plan.json")
    with open(plan, "w") as file:
        json.dump({"variants": LOOKS, "shots": shots}, file)
    signed_in = [] if who is None else ["--user", who[0], "--password", who[1]]
    run = subprocess.run(
        [CAPTURE, "--base", BASE, "--plan", plan, "--out", folder, "--proxy", PROXY, *signed_in],
        capture_output=True, text=True, timeout=3600,
    )
    print(run.stdout, run.stderr)
    assert run.returncode == 0, f"{out}: {run.stderr[-2000:]}"
    with open(os.path.join(folder, "report.json")) as file:
        for page in json.load(file):
            assert page["csp"] == [], f"the policy refused something: {page}"
            assert page["pageWidth"] <= page["width"], f"a page scrolls sideways: {page}"

def serve_pages(which):
    """Serve the admin pages from before this change, or this change's own."""
    where = "/specialisation/before" if which == "before" else ""
    box.succeed(f"/run/booted-system{where}/bin/switch-to-configuration test >&2")
    box.wait_for_open_port(8082)
    laptop.wait_until_succeeds(f"curl -sfk {BASE}/api/setup/claim", timeout=300)
