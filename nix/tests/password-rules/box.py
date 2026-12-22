# nix/tests/password-rules.nix, second part: a claimed box with two people.

box.start()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("nginx.service")
laptop.start()
laptop.wait_for_unit("socks.service")

def ask(path, cookie=None, data=None):
    args = f"-sk -w '\\n%{{http_code}}' '{BASE}{path}'"
    if cookie:
        args += f" -H 'Cookie: {cookie}'"
    if data is not None:
        laptop.succeed(f"printf %s {shlex.quote(json.dumps(data))} > /tmp/body")
        args += " -X POST -H 'Content-Type: application/json' --data-binary @/tmp/body"
    body, code = laptop.succeed(f"curl {args}").rsplit("\n", 1)
    return int(code), body

def call(path, cookie=None, data=None):
    code, body = ask(path, cookie, data)
    assert code < 300, (path, code, body)
    return json.loads(body) if body.strip().startswith(("{", "[")) else None

def refused(says, path, cookie, data):
    code, body = ask(path, cookie, data)
    assert code == 400 and says in body, (path, code, body)

LOGIN = (f"curl -sk -D - -o /dev/null {BASE}/auth/api/firstfactor -H 'Content-Type: application/json'"
         " --data-binary @/tmp/login")

def sign_in(name, password):
    laptop.succeed(f"printf %s {shlex.quote(json.dumps({'username': name, 'password': password}))} > /tmp/login")
    head = laptop.wait_until_succeeds(f"{LOGIN} | grep -i '^set-cookie: losos_session='", timeout=300)
    return head.split(": ", 1)[1].split(";")[0]

with subtest("the wizard lists the four rules every password keeps"):
    laptop.wait_until_succeeds(f"curl -sfk {BASE}/api/setup/claim | jq -e .ready", timeout=900)
    wizard = [shot("wizard", "/", "password-rules", [
        {"click": {"selector": "input[type=password]"}},
        {"type": "Salmon-river"},
        {"scroll": at("password-rules")},
    ])]
    if BEFORE:
        serve_pages("before")
        capture("before", wizard)
        serve_pages("after")
    capture("after", wizard)

with subtest("Matus claims the box and adds Eva"):
    call("/api/setup/claim", data={"name": "matus", "password": PASSWORD})
    box.wait_for_unit("losos-login.service")
    box.wait_for_open_port(9091)
    matus = sign_in("matus", PASSWORD)
    call("/api/people", matus, {"name": "eva", "displayName": "Eva Novak", "email": "eva@mattbox.local",
                                "password": EVA_PASSWORD, "groups": ["losos-account"]})
    eva = sign_in("eva", EVA_PASSWORD)
