# nix/tests/password-rules.nix, third part: saving rules, and what they hold.

SAVE = "/api/people/password-rules"
FISH = {"label": "Name a fish", "check": {"kind": "contains", "any": ["salmon", "trout"], "times": 1}}
RULES = [{"check": {"kind": "digitSum", "total": 25}}, {"check": {"kind": "month"}}, {"check": {"kind": "avoidsName"}}, FISH]
# 9 + 9 + 7 is 25, "may" is a month, and it names a fish.
KEEPS = "Salmon-may-997"
BREAKS = "Salmon-may-998"

def wanted(rules, example):
    return {"rules": {"rules": rules}, "example": example}

with subtest("only an administrator saves rules, and only ones a password can keep"):
    assert call("/api/password-rules", eva) == {"rules": []}
    assert ask("/api/password-rules")[0] == 401
    assert ask(SAVE, None, wanted(RULES, KEEPS))[0] == 401
    assert ask(SAVE, eva, wanted(RULES, KEEPS))[0] == 403
    for rules, example in (
        (RULES, BREAKS),
        (RULES, "may-997"),
        (RULES, ""),
        ([{"check": {"kind": "vibes"}}], KEEPS),
        ([{"check": {"kind": "pattern", "regex": "("}}], KEEPS),
        # Fine for Matus, but Eva could never choose a password again.
        ([{"check": {"kind": "contains", "any": ["eva"], "times": 1}}, {"check": {"kind": "avoidsName"}}], "Eva-salmon-river-42"),
        ([{"check": {"kind": "length", "min": 20}}] * 31, "Salmon-may-997-and-more"),
    ):
        code, body = ask(SAVE, matus, wanted(rules, example))
        assert code == 400 and "error" in body, (code, body)
        assert example == "" or example not in body, f"the answer repeats the example: {body}"
    assert call("/api/password-rules", eva) == {"rules": []}, "a refused save changed the rules"
    assert call(SAVE, matus, wanted(RULES, KEEPS)) == {"rules": RULES}
    assert call("/api/password-rules", eva) == {"rules": RULES}

with subtest("the example password is kept nowhere"):
    box.succeed("test -s /var/lib/losos-identity/password-rules.json")
    box.fail(f"grep -rF {KEEPS} /var/lib/losos /var/lib/losos-identity /var/lib/losos-login")
    box.fail(f"journalctl --no-pager | grep -F {KEEPS}")

with subtest("every way to set a password is held to the rules"):
    ida = {"name": "ida", "displayName": "Ida", "email": "ida@mattbox.local", "groups": ["losos-account"]}
    refused("25", "/api/people", matus, {**ida, "password": BREAKS})
    refused("name", "/api/people", matus, {**ida, "password": "Ida-Salmon-may-997"})
    call("/api/people", matus, {**ida, "password": KEEPS})
    sign_in("ida", KEEPS)
    refused("fish", "/api/people/password", matus, {"name": "ida", "password": "Pebble-may-997"})
    call("/api/people/password", matus, {"name": "ida", "password": "Trout-may-9943"})
    sign_in("ida", "Trout-may-9943")
    refused("25", "/api/set-password", eva, {"password": "Salmon-may-111"})

with subtest("a password from before the rules still signs in, and the rules outlive a restart"):
    eva = sign_in("eva", EVA_PASSWORD)
    box.succeed("systemctl restart lososd.service")
    box.wait_for_open_port(8082)
    assert call("/api/password-rules", eva) == {"rules": RULES}
    refused("25", "/api/set-password", eva, {"password": BREAKS})
    call("/api/set-password", eva, {"password": KEEPS})
    eva = sign_in("eva", KEEPS)
