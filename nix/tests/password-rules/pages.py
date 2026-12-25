# nix/tests/password-rules.nix, last part: the rules in a browser.

MATUS = ("matus", PASSWORD)
EVA = ("eva", KEEPS)

def new_password(ready):
    return shot("account", "/settings/account", ready, [
        {"click": at("account-new-password")},
        {"type": "Quiet-river-77"},
        {"scroll": at("account-password-save")},
    ])

def example(password):
    return [
        {"click": at("password-rules-example")},
        {"type": password},
        {"scroll": {"selector": "[data-testid=users-password-rules] .cm-editor"}},
        {"scroll": at("password-rules-examples")},
    ]

def rules_shot(name, steps):
    return shot(name, "/settings/users", "password-rules-example", [
        {"waitFor": {"selector": "[data-testid=users-password-rules] .cm-content"}},
        *steps,
    ])

EXAMPLES = [
    {"click": at("password-rules-examples")},
    {"waitFor": {"selector": "[data-example=longer] pre"}},
]
MISTAKE = [
    {"click": {"selector": "[data-testid=users-password-rules] .cm-line:nth-child(5)"}},
    {"press": "End"},
    {"type": "0 +"},
    {"waitFor": at("password-rules-flaw")},
    {"scroll": at("password-rules-examples")},
]

with subtest("the administrator writes rules and reads the examples"):
    capture("after", [
        rules_shot("rules", example(KEEPS)),
        rules_shot("broken", example(BREAKS)),
        rules_shot("mistake", MISTAKE),
        rules_shot("examples", EXAMPLES),
        rules_shot("examples-game", [*EXAMPLES, {"scroll": {"selector": "[data-example=month] pre"}}]),
    ], MATUS)

with subtest("whoever chooses a password sees which rules it keeps"):
    capture("after", [new_password("account-password")], EVA)

WORDS = {
    "en": ("At least 16 characters", "No word of ours", "No sign-in name"),
    "sk": ("Aspoň 16 znakov", "Žiadne z našich slov", "Bez prihlasovacieho mena"),
    "de": ("Mindestens 16 Zeichen", "Keines unserer Wörter", "Kein Anmeldename"),
}
if os.environ.get("LOSOS_HANDBOOK_SHOTS") == "1":
    for lang, words in WORDS.items():
        os.environ["LOSOS_HANDBOOK_LANGS"] = lang
        call(SAVE, matus, wanted(script(*words), KEEPS))
        handbook_pictures(laptop, BASE, *MATUS, [rules_shot("password-rules", example(KEEPS))], proxy=PROXY)
    call(SAVE, matus, wanted(RULES, KEEPS))

if BEFORE:
    with subtest("the same pages from before this change"):
        # The old pages read the old form, which the new box no longer sends.
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.succeed(f"printf %s {shlex.quote(json.dumps(OLD))} > {KEPT} && systemctl restart lososd.service")
        box.wait_for_open_port(8082)
        laptop.wait_until_succeeds(f"curl -sfk {BASE}/api/setup/claim", timeout=300)
        capture("before", [
            shot("rules", "/settings/users", "password-rule", [
                {"click": at("password-rules-presets")},
                {"waitFor": at("password-rules-preset-list")},
                {"click": {"selector": "[data-testid=password-rules-preset-list] [data-option=prime] [data-slot=switch]"}},
                {"click": at("password-rules-presets-done")},
                {"click": at("password-rules-example")},
                {"type": "Salmon-in-may-997"},
                {"scroll": at("password-rules-save")},
            ]),
            shot("examples", "/settings/users", "password-rule", [
                {"click": at("password-rules-presets")},
                {"waitFor": at("password-rules-preset-list")},
            ]),
        ], MATUS)
