# nix/tests/password-rules.nix, last part: the rules in a browser.

MATUS = ("matus", PASSWORD)
EVA = ("eva", KEEPS)

def rules_section(section):
    return shot("users", "/settings/users", section, [{"scroll": at("users-form")}, {"scroll": at(section)}])

def new_password(ready):
    return shot("account", "/settings/account", ready, [
        {"click": at("account-new-password")},
        {"type": "Salmon-river-42"},
        {"scroll": at("account-password-save")},
    ])

def preset(name):
    return {"click": {"selector": f"[data-testid=password-rules-preset-list] [data-option={name}] [data-slot=switch]"}}

DRAFT = [
    {"click": at("password-rules-presets")},
    {"waitFor": at("password-rules-preset-list")},
    preset("prime"),
    {"click": at("password-rules-presets-done")},
    {"click": at("password-rules-example")},
    {"type": "Salmon-may-9970"},
    {"scroll": at("password-rules-save")},
]

# One word more than a rule holds.
LONG_LIST = [
    {"click": at("password-rules-new")},
    {"waitFor": at("password-rule-kind")},
    {"select": {"label": "The password", "value": "avoids"}},
    {"click": at("password-rule-words")},
    {"type": ", ".join(f"word{number}" for number in range(1, 52))},
]

with subtest("the administrator sees the rules and adds to them"):
    capture("after", [
        rules_section("users-password-rules"),
        shot("draft", "/settings/users", "password-rule", DRAFT),
        shot("presets", "/settings/users", "password-rule", DRAFT[:2]),
        shot("write", "/settings/users", "password-rule", [
            {"click": at("password-rules-new")},
            {"waitFor": at("password-rule-kind")},
        ]),
        shot("long-list", "/settings/users", "password-rule", LONG_LIST),
    ], MATUS)

with subtest("whoever chooses a password sees which rules it keeps"):
    capture("after", [new_password("account-password")], EVA)

handbook_pictures(laptop, BASE, *MATUS, [
    shot("password-rules", "/settings/users", "password-rule", [
        *DRAFT[:-3],
        {"click": at("password-rules-example")},
        {"type": "Salmon-in-may-997"},
        {"scroll": at("password-rules-save")},
    ]),
], proxy=PROXY)

if BEFORE:
    with subtest("the same pages from before this change"):
        serve_before()
        capture("before", [rules_section("users-rules")], MATUS)
        capture("before", [new_password("account-password")], EVA)
