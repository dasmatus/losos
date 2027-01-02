import json
import os
import subprocess

API = "http://127.0.0.1:8082"
URL = "https://mattbox.local"
OFF = "/run/booted-system/specialisation/gifsOff/bin/switch-to-configuration test"
NO_KEY = OFF.replace("gifsOff", "noKey")
ON = "/run/booted-system/bin/switch-to-configuration test"
TENOR_LINK = "https://tenor.com/view/salmon-linux-dobra-praca-gif-15689004941277764080"

ROOM = "Salmon Linux"
COMPOSER = {"selector": "[data-slot=mention-field]"}
GIF_BUTTON = {"selector": "[data-slot=gif-button]"}
GRID_PICTURE = {"selector": "[data-slot=gif-grid] img"}
OPEN_ROOM = [{"waitFor": {"text": ROOM}}, {"click": {"text": ROOM}}, {"waitFor": COMPOSER}]
PICKER = OPEN_ROOM + [{"click": GIF_BUTTON}, {"waitFor": GRID_PICTURE}, {"sleep": 1500}]

start_all()
web.wait_for_unit("nginx.service")
web.wait_for_unit("socks.service")
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("losos-chat.service")


def capture(name, shots):
    out = os.path.join(os.environ.get("out", os.getcwd()), name)
    plan = os.path.join(out, "plan.json")
    os.makedirs(out, exist_ok=True)
    with open(plan, "w") as f:
        json.dump({"width": 1280, "height": 800, "shots": shots}, f)
    ran = subprocess.run(
        [CAPTURE, "--base", URL, "--plan", plan, "--out", out, "--proxy", "socks5://127.0.0.1:1080",
         "--user", "matus", "--password", "Correct-Horse-Battery-9"],
        capture_output=True, text=True, timeout=2400,
    )
    print(ran.stdout, ran.stderr)
    assert ran.returncode == 0, ran.stderr
    with open(os.path.join(out, "report.json")) as f:
        report = json.load(f)
    # A GIF the page's own policy refused would be a broken picture here.
    assert all(not shot["csp"] for shot in report), report


def chat_view():
    return json.loads(box.succeed(f"curl -sf -H 'Authorization: Bearer {spare}' -H 'X-Losos-As: matus' {API}/api/chat"))


def chat_policy():
    headers = web.succeed(f"curl -skI {URL}/chat/").lower()
    return next(line for line in headers.splitlines() if line.startswith("content-security-policy:"))


with subtest("the claim makes Matus"):
    answer = box.succeed(f"curl -sf -X POST -H 'Content-Type: application/json' {API}/api/setup/claim "
                         "-d '{\"name\": \"matus\", \"password\": \"Correct-Horse-Battery-9\"}'")
    spare = json.loads(answer)["token"]
    box.wait_until_succeeds(f"curl -sf -H 'Authorization: Bearer {spare}' -H 'X-Losos-As: matus' {API}/api/chat | grep -q '\"available\":true'", timeout=900)

with subtest("off, as main ships it: no GIFs offered and none let in"):
    box.succeed(OFF)
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_until_succeeds(f"curl -sf -H 'Authorization: Bearer {spare}' -H 'X-Losos-As: matus' {API}/api/chat | grep -q '\"available\":true'", timeout=300)
    assert chat_view()["gifs"] == {"giphy": None, "tenor": False}, chat_view()
    policy = chat_policy()
    assert "giphy" not in policy and "tenor" not in policy, policy
    capture("before", [{"live": True, "name": "composer", "path": "/chat/", "waitFor": {"role": "button", "name": "New room"},
                        "steps": [{"click": {"role": "button", "name": "New room"}}, {"click": {"role": "textbox", "name": "Name"}},
                                  {"type": ROOM}, {"click": {"role": "button", "name": "Create"}}, {"waitFor": COMPOSER}, {"sleep": 1500}]}])

with subtest("GIPHY on without a key: none offered, none let in, and Settings names the key"):
    row = {"selector": "[data-option='chat.gifs.giphy.enable'] label"}
    # The switch is in the folded group of the chat features.
    fold = {"selector": "[data-group=talk] [data-slot=accordion-trigger]"}
    capture("features", [{"live": True, "name": "giphy", "path": "/settings/features", "waitFor": fold,
                          "steps": [{"click": fold}, {"waitFor": row}, {"hover": row}, {"waitFor": {"selector": "[data-slot=hint-popup]"}}, {"sleep": 800}]}])
    box.succeed(NO_KEY)
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_until_succeeds(f"curl -sf -H 'Authorization: Bearer {spare}' -H 'X-Losos-As: matus' {API}/api/chat | grep -q '\"available\":true'", timeout=300)
    assert chat_view()["gifs"] == {"giphy": None, "tenor": False}, chat_view()
    assert "giphy" not in chat_policy(), chat_policy()

with subtest("on: the key, the rating and Tenor reach the page, and its policy lets them in"):
    box.succeed(ON)
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_until_succeeds(f"curl -sf -H 'Authorization: Bearer {spare}' -H 'X-Losos-As: matus' {API}/api/chat | grep -q '\"available\":true'", timeout=300)
    assert chat_view()["gifs"] == {"giphy": {"key": "standInKey0123", "rating": "pg"}, "tenor": True}, chat_view()
    policy = chat_policy()
    assert "img-src 'self' data: blob: https://*.giphy.com" in policy, policy
    assert "connect-src 'self' https://api.giphy.com" in policy, policy
    assert "frame-src https://tenor.com" in policy, policy
    web.succeed("curl -skf https://tenor.com/embed/15689004941277764080 | grep -q tenor.webp")

with subtest("after: the picker, a GIF sent, the Tenor tab and a Tenor link"):
    capture("after", [
        {"live": True, "name": "composer", "path": "/chat/", "waitFor": {"text": ROOM},
         "steps": OPEN_ROOM + [{"waitFor": GIF_BUTTON}, {"sleep": 1500}]},
        {"live": True, "name": "picker", "path": "/chat/", "waitFor": {"text": ROOM}, "steps": PICKER},
        {"live": True, "name": "terms", "path": "/chat/", "waitFor": {"text": ROOM},
         "steps": PICKER + [{"hover": {"selector": "[data-slot=giphy-terms]"}}, {"waitFor": {"selector": "[data-slot=hint-popup]"}}, {"sleep": 800}]},
        {"live": True, "name": "search", "path": "/chat/", "waitFor": {"text": ROOM},
         "steps": PICKER + [{"type": "merge"}, {"waitFor": {"selector": "[data-slot=gif-grid] button[title='merge conflict']"}}, {"sleep": 1500}]},
        {"live": True, "name": "sent", "path": "/chat/", "waitFor": {"text": ROOM},
         "steps": PICKER + [{"click": {"selector": "[data-slot=gif-grid] button[title='ship it']"}},
                            {"waitFor": {"selector": "[data-slot=chat-gif][data-gif-provider=giphy] img"}}, {"sleep": 2500}]},
        {"live": True, "name": "tenor-tab", "path": "/chat/", "waitFor": {"text": ROOM},
         "steps": PICKER + [{"click": {"role": "tab", "name": "Tenor"}}, {"waitFor": {"selector": "[data-slot=tenor-open]"}}, {"sleep": 800}]},
        {"live": True, "name": "tenor-embed", "path": "/chat/", "waitFor": {"text": ROOM},
         "steps": OPEN_ROOM + [{"click": COMPOSER}, {"type": TENOR_LINK}, {"press": "Enter"},
                               {"waitFor": {"selector": "iframe[data-gif-provider=tenor]"}}, {"sleep": 4000}]},
    ])

with subtest("the box kept no copy of a GIF: the message holds an id and a link"):
    box.fail("grep -rl SalmonShipIt01 /home/notshared/data/chat/synapse/media_store 2>/dev/null | grep -q .")
