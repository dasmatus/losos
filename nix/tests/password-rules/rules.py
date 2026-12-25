# nix/tests/password-rules.nix, third part: saving rules, and what they hold.

SAVE = "/api/people/password-rules"
KEPT = "/var/lib/losos-identity/password-rules.json"
OLD = {"rules": [
    {"check": {"kind": "digitSum", "total": 25}},
    {"check": {"kind": "month"}},
    {"label": "Name a fish", "check": {"kind": "contains", "any": ["salmon", "trout"], "times": 1}},
]}

def script(length, words, name):
    return f"""// Words everyone here would try first
let ours = ["losos", "mattbox"];

rule "{length}" {{
    password.len() >= 16
}}

rule "{words}" {{
    !password.has(ours)
}}

rule "{name}" {{
    !password.has(name)
}}
"""

RULES = script("At least 16 characters", "No word of ours", "No sign-in name")
KEEPS = "Quiet-river-7731"
BREAKS = "Quiet-river-77"

def wanted(rules, example):
    return {"script": rules, "example": example}

with subtest("rules saved before the language came hold as before, written in it"):
    box.succeed(f"printf %s {shlex.quote(json.dumps(OLD))} > {KEPT}")
    box.succeed("systemctl restart lososd.service")
    box.wait_for_open_port(8082)
    told = call("/api/password-rules", eva)
    assert list(told) == ["script"] and told["script"].count("rule \"") == 3, told
    assert 'rule "Name a fish"' in told["script"], told
    refused("25", "/api/set-password", eva, {"password": "Salmon-may-998"})
    refused("fish", "/api/set-password", eva, {"password": "Pebble-may-997"})
    call("/api/set-password", eva, {"password": "Salmon-may-997"})
    # What the box wrote can be saved again as it is.
    assert call(SAVE, matus, wanted(told["script"], "Salmon-may-997")) == told
    assert call(SAVE, matus, wanted("", "")) == {"script": ""}
    call("/api/set-password", eva, {"password": EVA_PASSWORD})
    eva = sign_in("eva", EVA_PASSWORD)

with subtest("only an administrator saves rules, and only ones a password can keep"):
    assert ask("/api/password-rules")[0] == 401
    assert ask(SAVE, None, wanted(RULES, KEEPS))[0] == 401
    assert ask(SAVE, eva, wanted(RULES, KEEPS))[0] == 403
    for rules, example, says in (
        (RULES, BREAKS, "At least 16"),
        (RULES, "", "example password"),
        ("// nothing", KEEPS, "at least one rule"),
        ('rule "a" { password.len( }', KEEPS, "line 1"),
        ('rule "a" {\n password.lenght() > 2 }', KEEPS, "line 2"),
        ('rule "a" { password.matches("(") }', KEEPS, "regular expression"),
        # A script gets no file and no program, and is stopped when it does not end.
        ('rule "a" { open_file("/etc/passwd") }', KEEPS, "open_file"),
        ('import "a" as b; rule "a" { true }', KEEPS, "line 1"),
        ('rule "a" { loop {} }', KEEPS, "too many steps"),
        # Fine for Matus, but Eva could never choose a password again.
        ('rule "a" { password.has("eva") && !password.has(name) }', "Eva-river-7731", "eva"),
        ('rule "a" { true }\n' * 31, KEEPS, "30"),
    ):
        code, body = ask(SAVE, matus, wanted(rules, example))
        assert code == 400 and says in body, (rules, code, body)
        assert example == "" or example not in body, f"the answer repeats the example: {body}"
    assert ask(SAVE, matus, {"rules": OLD, "example": KEEPS})[0] == 400
    assert call("/api/password-rules", eva) == {"script": ""}, "a refused save changed the rules"
    assert call(SAVE, matus, wanted(RULES, KEEPS)) == {"script": RULES}
    assert call("/api/password-rules", eva) == {"script": RULES}

with subtest("the example password is kept nowhere"):
    box.succeed(f"test -s {KEPT}")
    box.fail(f"grep -rF {KEEPS} /var/lib/losos /var/lib/losos-identity /var/lib/losos-login")
    box.fail(f"journalctl --no-pager | grep -F {KEEPS}")

with subtest("every way to set a password is held to the rules"):
    ida = {"name": "ida", "displayName": "Ida", "email": "ida@mattbox.local", "groups": ["losos-account"]}
    refused("At least 16", "/api/people", matus, {**ida, "password": BREAKS})
    refused("name", "/api/people", matus, {**ida, "password": "Ida-quiet-river-7731"})
    call("/api/people", matus, {**ida, "password": KEEPS})
    sign_in("ida", KEEPS)
    refused("word of ours", "/api/people/password", matus, {"name": "ida", "password": "LosOS-river-7731"})
    call("/api/people/password", matus, {"name": "ida", "password": "Trout-river-7731"})
    sign_in("ida", "Trout-river-7731")
    refused("At least 16", "/api/set-password", eva, {"password": BREAKS})

with subtest("the rules outlive a restart"):
    box.succeed("systemctl restart lososd.service")
    box.wait_for_open_port(8082)
    assert call("/api/password-rules", eva) == {"script": RULES}
    refused("At least 16", "/api/set-password", eva, {"password": BREAKS})
    call("/api/set-password", eva, {"password": KEEPS})
    eva = sign_in("eva", KEEPS)
