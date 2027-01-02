spare = boot()
BOTS = [
    ("scribe", "Scribe", "You write release notes."),
    ("reviewer", "Reviewer", "You check what the others wrote."),
    ("stranger", "Stranger", "You are never invited."),
]


def joined(room, *bots):
    until(f"{bots} in {room}", lambda: all(member("matus", room, bot).get("membership") == "join" for bot in bots))


def answered(room, bot, count=1):
    return until(f"{count} answers of {bot}", lambda: (lambda got: got if len(got) >= count else None)(answers(room, bot)))


def quiet(before):
    """Nobody asked the model anything since `before`."""
    time.sleep(15)
    assert len(asked()) == before, asked()[before:]


with subtest("an invited assistant joins the group room by itself"):
    lososd(spare, "POST", "/api/people", {"name": "peter", "displayName": "Peter", "password": PASSWORD, "groups": []})
    for slug, display, prompt in BOTS:
        lososd(spare, "POST", "/api/tag/assistants", {"slug": slug, "display": display, "prompt": prompt, "clearance": "internal"})
    lososd(spare, "POST", "/api/chat/session", {}, "peter")
    team = make_room("matus", "Installer team", ["peter", "tag-scribe", "tag-reviewer"])
    matrix("peter", "POST", f"/v3/join/{urllib.parse.quote(team)}", {})
    joined(team, "tag-scribe", "tag-reviewer")

with subtest("it hears the room and says nothing until it is named"):
    say("peter", team, "The freeze is on Friday.")
    say("matus", team, "Good, that gives us three days.")
    quiet(0)

with subtest("named in m.mentions alone, it answers from what the room said"):
    say("matus", team, "Scribe, when is the freeze?", ["tag-scribe"])
    assert answered(team, "tag-scribe") == ["Peter said the freeze is on Friday."]
    prompt = asked()[-1]
    assert "Question: Scribe, when is the freeze?" in prompt, prompt
    assert "The freeze is on Friday." in prompt and "three days" in prompt, prompt
    assert "You write release notes." in prompt, prompt

with subtest("named by handle, it answers and hands the turn to a member"):
    first = say("matus", team, "@scribe write the release notes")
    answered(team, "tag-scribe", 2)
    checked = answered(team, "tag-reviewer")
    assert checked[0].startswith("Reads well."), checked
    prompt = asked()[-1]
    assert "You check what the others wrote." in prompt, prompt
    assert "Draft for 0.9" in prompt.rsplit("Question: ", 1)[0], prompt

with subtest("a greeting gets a short prompt, with the assistant's own words and no material"):
    say("matus", team, "@scribe yo")
    answered(team, "tag-scribe", 3)
    prompt = asked()[-1]
    assert prompt.startswith("You are Scribe,") and "You write release notes." in prompt, prompt
    assert "<material>" not in prompt and "The freeze" not in prompt, prompt

with subtest("an assistant outside the room is not handed the turn"):
    before = len(asked())
    say("matus", team, "@scribe ask the stranger")
    answered(team, "tag-scribe", 4)
    quiet(before + 1)

with subtest("an edit asks nothing again, and neither does a new start"):
    before = len(asked())
    say("matus", team, "* @scribe write the release notes!", ["tag-scribe"],
        {"rel_type": "m.replace", "event_id": first}, "@scribe write the release notes!")
    quiet(before)
    box.systemctl("restart lososd.service")
    chat_up(spare)
    quiet(before)
    say("matus", team, "@reviewer still there?")
    answered(team, "tag-reviewer", 2)

with subtest("an encrypted room is declined, and left once it becomes one"):
    sealed = make_room("matus", "Payroll", ["tag-scribe"], [MEGOLM])
    gone = until("the invitation declined", lambda: (lambda now: now if now.get("membership") == "leave" else None)(member("matus", sealed, "tag-scribe")))
    assert gone["reason"] == "Assistants can't read encrypted rooms.", gone
    later = make_room("matus", "Later sealed", ["tag-scribe"])
    joined(later, "tag-scribe")
    matrix("matus", "PUT", f"/v3/rooms/{urllib.parse.quote(later)}/state/m.room.encryption", MEGOLM["content"])
    until("the room left", lambda: member("matus", later, "tag-scribe").get("membership") == "leave")

with subtest("in the browser: a room made with two assistants, and a turn between them"):
    question = "@scribe write the release notes"
    names = {"role": "button", "name": "New room"}
    # Closed dialogs keep a "Name" field of their own.
    named = lambda value: [{"click": {"selector": "dialog[open] input[required]"}}, {"type": value}]
    pick = lambda bot: [{"click": {"selector": f"button:has-text('@tag-{bot}:')"}}, {"waitFor": {"selector": f"[data-room-invites] li:has-text('{bot.title()}')"}}]
    capture("shots", [
        {"name": "chat", "path": "/chat/", "live": True, "waitFor": {"text": "Installer team"}, "steps": [{"sleep": 1500}]},
        {"name": "new-room", "path": "/chat/", "live": True, "waitFor": {"text": "Installer team"},
         "steps": [{"click": names}, *named("Salmon Linux 0.9"), *pick("scribe"), *pick("reviewer"),
                   {"waitFor": {"selector": "[data-room-in-the-clear]"}}, {"sleep": 1000}]},
        {"name": "group", "path": "/chat/", "live": True, "waitFor": {"text": "Installer team"},
         "steps": [{"click": names}, *named("Salmon Linux 0.9"), *pick("scribe"), *pick("reviewer"),
                   {"click": {"role": "button", "name": "Create"}}, {"waitFor": {"selector": "[data-slot=mention-field]"}},
                   {"sleep": 20000}, {"click": {"selector": "[data-slot=mention-field]"}}, {"type": question}, {"sleep": 500},
                   {"press": "Escape"}, {"press": "Enter"},
                   {"waitFor": {"selector": "text=Reads well."}, "timeout": 180000}, {"sleep": 2000}]},
        {"name": "encrypted-invite", "path": f"/chat/#/room/{urllib.parse.quote(sealed, safe='')}", "live": True, "waitFor": {"selector": "[data-slot=mention-field]"},
         "steps": [{"click": {"role": "button", "name": "Invite"}}, {"click": {"selector": "button:has-text('@tag-scribe:')"}},
                   {"waitFor": {"selector": "[data-invite-refused]"}}, {"sleep": 1000}]},
        {"name": "settings-invite", "path": f"/chat/#/room/{urllib.parse.quote(team, safe='')}", "live": True, "waitFor": {"selector": "[data-slot=mention-field]"},
         "steps": [{"click": {"role": "button", "name": "Room settings"}}, {"click": {"selector": "dialog[open] button:has-text('Invite')"}}, {"sleep": 1500},
                   {"waitFor": {"selector": "dialog[open][aria-labelledby=chat-invite] button:has-text('@tag-stranger:')"}},
                   {"waitFor": {"selector": "dialog[open][aria-labelledby=chat-settings]"}}]},
        {"name": "new-assistant", "path": "/chat/", "live": True, "waitFor": {"text": "Installer team"},
         "steps": [{"click": {"role": "button", "name": "Message someone"}}, {"click": {"role": "button", "name": "New Assistant"}},
                   *named("Scribe"), {"fill": {"label": "What it does", "value": "You write release notes."}}, {"sleep": 1000}]},
    ])

with subtest("with AI switched off no assistant joins or answers"):
    before = len(asked())
    box.succeed("/run/current-system/specialisation/aiOff/bin/switch-to-configuration test", timeout=900)
    chat_up(spare)
    off = make_room("matus", "No assistants today", ["tag-scribe"])
    say("matus", team, "@scribe write the release notes")
    quiet(before)
    assert member("matus", off, "tag-scribe")["membership"] == "invite"
