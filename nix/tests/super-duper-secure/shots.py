import os
import subprocess

URL = "https://mattbox.local"
BEFORE = "/run/current-system/specialisation/modeOff/bin/switch-to-configuration test"
AFTER = "/run/booted-system/bin/switch-to-configuration test"


def capture(name, shots, variants=None):
    out = os.path.join(os.environ.get("out", os.getcwd()), name)
    plan = os.path.join(out, "plan.json")
    os.makedirs(out, exist_ok=True)
    with open(plan, "w") as f:
        json.dump({"width": 1280, "height": 800, "shots": shots, **({"variants": variants} if variants else {})}, f)
    ran = subprocess.run(
        [CAPTURE, "--base", URL, "--plan", plan, "--out", out, "--proxy", "socks5://127.0.0.1:1080",
         "--user", "matus", "--password", "Correct-Horse-Battery-9"],
        capture_output=True, text=True, timeout=2400,
    )
    print(ran.stdout, ran.stderr)
    assert ran.returncode == 0, ran.stderr


ROOMS = {"role": "region", "name": "Conversations"}
NEW = {"role": "button", "name": "New SDSMM chat"}
COMPOSER = {"selector": "[data-slot=mention-field]"}
NOTICE = [
    {"click": {"role": "button", "name": "New room"}}, {"click": {"role": "textbox", "name": "Name"}}, {"type": "Accounts"},
    {"click": {"role": "button", "name": "Create"}}, {"waitFor": COMPOSER}, {"click": COMPOSER},
    {"type": "Let's commit tax fraud."},
]

with subtest("before: LosOS Chat without the mode"):
    relay.wait_for_unit("socks.service")
    box.succeed(BEFORE)
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    capture("before", [{"live": True, "name": "chat-list", "path": "/chat/", "waitFor": ROOMS, "settle": 3000}])

with subtest("after: the mode in LosOS Chat"):
    box.succeed(AFTER)
    box.wait_for_unit("losos-super-duper-secure-messaging.service")
    box.wait_for_open_port(8082)
    box.wait_for_open_port(5225)
    until("Matus's chats to answer again", lambda: len(ok(f"{BASE}/chats", "matus")["chats"]) >= 2)
    contact = f"/chat/#/super-duper-secure/contact/{to_eva['id']}"
    group_path = f"/chat/#/super-duper-secure/group/{made['id']}"
    capture("after", [
        {"live": True, "name": "chat-list", "path": "/chat/", "waitFor": {"text": "Taxes 2026"}, "settle": 3000},
        {"live": True, "name": "new-chat-invitation", "path": "/chat/", "waitFor": NEW,
         "steps": [{"click": NEW}, {"waitText": "This invitation works once."}]},
        {"live": True, "name": "new-chat-use", "path": "/chat/", "waitFor": NEW,
         "steps": [{"click": NEW}, {"click": {"role": "tab", "name": "Use an invitation"}}, {"sleep": 500}]},
        {"live": True, "name": "new-chat-group", "path": "/chat/", "waitFor": NEW,
         "steps": [{"click": NEW}, {"click": {"role": "tab", "name": "New group"}},
                   {"fill": {"label": "Group name", "value": "Lawyer and me"}}]},
        {"live": True, "name": "conversation", "path": contact, "waitFor": {"text": SECRET}, "settle": 2000},
        # The same conversation scrolled to its composer: one line, like a room's.
        {"live": True, "name": "conversation-composer", "path": contact, "waitFor": {"text": SECRET},
         "steps": [{"click": COMPOSER}, {"type": "Draft"}, {"sleep": 1000}]},
        {"live": True, "name": "group", "path": group_path, "waitFor": {"text": GROUP_SECRET}, "settle": 2000},
        # A sent message leaves the composer one line tall, and the room
        # list draws the preview's Markdown instead of its asterisks.
        {"live": True, "name": "room-preview", "path": "/chat/", "waitFor": ROOMS, "steps": [
            {"click": {"role": "button", "name": "New room"}}, {"click": {"role": "textbox", "name": "Name"}}, {"type": "Notes"},
            {"click": {"role": "button", "name": "Create"}}, {"waitFor": COMPOSER}, {"click": COMPOSER},
            {"type": "**Hello**, how are you?"}, {"press": "Enter"}, {"waitFor": {"selector": "[role=log] strong"}, "timeout": 60000},
            {"sleep": 1500}]},
        # Switched to SDSMM, the group's room keeps its messages and has no composer.
        {"live": True, "name": "room-switched", "path": "/chat/", "waitFor": ROOMS, "steps": [*NOTICE,
            {"waitFor": {"selector": "[data-law-notice]"}, "timeout": 300000},
            {"click": {"role": "button", "name": "Switch to SDSMM"}},
            {"gone": {"selector": "[data-law-notice]"}},
            {"click": {"selector": "section:has-text('Rooms') button:has-text('Accounts')"}},
            {"hover": {"text": "This is the start of the conversation."}}, {"waitFor": {"selector": "[data-super-duper-secure-suggestion]"}}, {"absent": {"selector": "[role=main] [data-slot=mention-field], main [data-slot=mention-field]"}}, {"sleep": 1000}]},
        # The conversations on another page: the same rows as on Chat's.
        {"live": True, "name": "sidebar-elsewhere", "path": "/chat/", "waitFor": ROOMS, "steps": [{"sleep": 3000}, {"goto": "/"},
            {"click": {"selector": "[data-slot=sidebar-menu-item]:has(a[href='/chat/']) [data-slot=sidebar-menu-action]"}},
            {"waitFor": {"selector": "[data-chat-names]"}}, {"sleep": 1000}]},
    ])
    # The notice names Slovak law in Slovakia and no statute outside the EEA,
    # and Send and attaching stay disabled until the conversation moves to SDSMM.
    for zone, suffix, title in [("Europe/Bratislava", None, "The law requires this to stay confidential"),
                                ("America/New_York", "elsewhere", "This is usually kept confidential by law")]:
        capture("after", [{"live": True, "name": "law-notice", "path": "/chat/", "waitFor": ROOMS, "steps": NOTICE + [
            {"waitFor": {"text": title}, "timeout": 300000},
            {"waitFor": {"selector": "button[data-send-locked]:disabled"}},
            {"waitFor": {"selector": "button[data-attach-locked]:disabled"}}, {"sleep": 800}]}],
            variants=[{"suffix": suffix, "timezoneId": zone}])
    # Everyday lines raise no notice, nor does the address an assistant picked
    # from the @ list leaves there. "This isn't confidential" lets a flagged text go, emptying the
    # message box takes the notice away, and the next text is checked again.
    CLEAR = [{"press": "Control+A"}, {"press": "Backspace"}]
    HARMLESS = ["Hi Eva, chat is up on the box.", "It's end to end encrypted, and nobody needs a chat password.",
                "Nice. Can we plan the holiday here?", "Yes, I'll make a room for it tonight.", "Somewhere with a lake."]
    typed = [step for line in HARMLESS for step in CLEAR + [{"type": line}, {"sleep": 2500}, {"absent": {"selector": "[data-law-notice]"}}]]
    capture("after", [{"live": True, "name": "law-notice-harmless", "path": "/chat/", "waitFor": ROOMS, "steps": [
        {"click": {"role": "button", "name": "New room"}}, {"click": {"role": "textbox", "name": "Name"}},
        {"type": "Holiday"}, {"click": {"role": "button", "name": "Create"}}, {"waitFor": COMPOSER},
        {"click": COMPOSER}, *typed, *CLEAR, {"type": "@tag-losos-tag:mattbox.local "}, {"sleep": 4000},
        {"absent": {"selector": "[data-law-notice]"}}, *CLEAR, {"type": "The biopsy came back malignant."},
        {"waitFor": {"selector": "[data-law-notice=health]"}, "timeout": 300000},
        *CLEAR, {"gone": {"selector": "[data-law-notice]"}},
        {"type": "The biopsy came back malignant."}, {"waitFor": {"selector": "[data-law-notice=health]"}, "timeout": 300000},
        {"click": {"role": "button", "name": "This isn't confidential"}}, {"gone": {"selector": "[data-law-notice]"}},
        {"gone": {"selector": "button[data-send-locked]"}}, {"click": COMPOSER}, {"press": "Enter"},
        {"waitFor": {"selector": "[role=log] :text('biopsy')"}, "timeout": 60000},
        {"type": "My password is hunter2."}, {"waitFor": {"selector": "[data-law-notice=credentials]"}, "timeout": 60000}]}])
