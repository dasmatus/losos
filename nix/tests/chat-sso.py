# The chat VM test's subtest for other Matrix apps (Element and the rest):
# single sign-on through LosOS Login. nix/tests/chat.nix reads it into its
# test script, inside the flow that defines call, curl, eva, q, et and juraj.
with subtest("another Matrix app signs in with LosOS Login and keeps only its token"):
    # The flows an app such as Element reads: single sign-on through
    # LosOS Login, and no password.
    code, body = call("/_matrix/client/v3/login")
    assert code == 200, (code, body)
    flows = json.loads(body)["flows"]
    sso = [f for f in flows if f["type"] == "m.login.sso"]
    assert sso and sso[0]["identity_providers"][0]["name"] == "LosOS Login", flows
    assert not [f for f in flows if f["type"] == "m.login.password"], flows
    app = urllib.parse.quote("http://element.test/#/home", safe="")
    start = f"/_matrix/client/v3/login/sso/redirect/cas?redirectUrl={app}"
    # Nobody signed in: off to LosOS Login, and back here after.
    loc = curl(f"-o /dev/null -w '%{{redirect_url}}' 'https://{HOST}{start}'")
    assert f"https://{HOST}/auth/?rd=" in loc, loc
    assert urllib.parse.quote(f"https://{HOST}/_matrix/client/v3/login/sso/redirect", safe="") in loc, loc
    # Signed in: a ticket for Synapse.
    loc = curl(f"-o /dev/null -w '%{{redirect_url}}' -H 'Cookie: {eva}' 'https://{HOST}{start}'")
    assert "/_matrix/client/r0/login/cas/ticket?" in loc and "ticket=ST-" in loc, loc
    # Synapse checks the ticket with lososd and hands the app a login token.
    page = curl(f"-H 'Cookie: {eva}' -D - '{loc}'")
    m = re.search(r"loginToken=([A-Za-z0-9_.~-]+)", page)
    assert m, page
    # The same ticket again opens nothing.
    again = curl(f"-H 'Cookie: {eva}' '{loc}'")
    assert "loginToken=" not in again, again
    # The app, with no LosOS Login cookie, turns it into its own device.
    code, body = call("/_matrix/client/v3/login", method="POST", data={
        "type": "m.login.token", "token": m.group(1),
        "initial_device_display_name": "Element"})
    assert code == 200, (code, body)
    signed = json.loads(body)
    assert signed["user_id"] == f"@eva:{HOST}", signed
    at = signed["access_token"]
    code, body = call("/_matrix/client/v3/account/whoami", token=at)
    assert code == 200 and json.loads(body)["user_id"] == f"@eva:{HOST}", (code, body)
    code, body = call(f"/_matrix/client/v3/rooms/{q}/send/m.room.message/e1", method="PUT",
                      token=at, data={"msgtype": "m.text", "body": "Hello from Element."})
    assert code == 200, (code, body)
    # The page's own device still needs LosOS Login.
    assert whoami(None, et)[0] == 401
    # However the token is spelled: percent-encoded in the query, twice,
    # or one Synapse does not know.
    enc = "".join(f"%{b:02X}" for b in et.encode())
    assert call(f"/_matrix/client/v3/account/whoami?access_token={enc}")[0] == 401
    assert call(f"/_matrix/client/v3/account/whoami?access_token={at}", token=at)[0] == 403
    assert call("/_matrix/client/v3/account/whoami", token="not-a-token")[0] == 401
    # Muted in the app as on the page.
    assert call("/api/moderation/mute", juraj, method="POST", data={"name": "eva", "minutes": 60})[0] == 200
    code, body = call(f"/_matrix/client/v3/rooms/{q}/send/m.room.message/e2", method="PUT",
                      token=at, data={"msgtype": "m.text", "body": "Muted?"})
    assert code == 403, (code, body)
    assert call("/api/moderation/unmute", juraj, method="POST", data={"name": "eva"})[0] == 200
    # Synapse asks lososd only through nginx's loopback listener; lososd's
    # own port stays closed to the account Synapse runs as.
    box.fail("runuser -u notshared -- curl -sf -m 5 http://127.0.0.1:8082/internal/chat/cas/proxyValidate")
    box.succeed("curl -s -m 5 'http://127.0.0.1:8009/proxyValidate?ticket=ST-x&service=x' | grep -q INVALID_TICKET")
