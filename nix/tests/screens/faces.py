# The team in the handbook's pictures: Juraj's display name, a portrait
# for everyone with an account, and one for every contact that has none.
# `box` is the machine. `extra` adds accounts the pictures need.
def team_faces(box, extra=()):
    import json
    import shlex

    team = {
        "juraj": "Juraj Sedliačik",
        "eva": "Eva Lipková",
        "peter": "Peter Klenovec",
        "zuzana": "Zuzana Kmeťová",
        "marek": "Marek Pavúčik",
        "ondrej": "Ondrej Žihlavník",
        "lucia": "Lucia Drieňová",
        "ivana": "Ivana Kovalčíková",
        "silvia": "Silvia Malinová",
        "tibor": "Tibor Dlhý",
    }
    cloud = "/run/losos-cloud/http.sock"

    def send(where, method, headers, body):
        given = " ".join(f"-H {shlex.quote(h)}" for h in headers)
        return box.succeed(f"curl -sS --fail-with-body --max-time 300 -X {method} {given} --data-binary {shlex.quote(body)} {where}")

    # lososd takes the person's name from root on loopback, as from nginx.
    def lososd(person, method, path, kind, body):
        return send(f"http://127.0.0.1:8082{path}", method, [f"Remote-User: {person}", f"Content-Type: {kind}"], body)

    def files(method, path, kind, body):
        owner = ["X-Losos-Cloud-User: notshared", "X-Losos-Cloud-Login: juraj", f"Content-Type: {kind}"]
        return json.loads(send(f"--unix-socket {cloud} http://localhost/cloud/api{path}", method, owner, body))

    for name in extra:
        account = {"name": name, "displayName": team[name], "password": f"{name.title()}-Long-Password-9", "groups": ["losos-account"]}
        lososd("juraj", "POST", "/api/people", "application/json", json.dumps(account))
    everyone = json.loads(box.succeed("cat /var/lib/losos-identity/users.yml"))["users"]
    if "juraj" in everyone:
        lososd("juraj", "POST", "/api/account", "application/json", json.dumps({"displayName": team["juraj"]}))
    for name in team:
        if name in everyone:
            groups = everyone[name]["groups"]
            if not {"losos-account", "losos-admins"} & set(groups):
                access = {"name": name, "groups": [*groups, "losos-account"]}
                lososd("juraj", "POST", "/api/people/access", "application/json", json.dumps(access))
            lososd(name, "PUT", "/api/account/picture", "image/jpeg", f"@{FACES}/{name}.jpg")

    if box.execute(f"test -S {cloud}")[0] != 0:
        return
    asked = files("POST", "/graphql", "application/json", json.dumps({"query": "{ contacts { contacts { id name photo } } }"}))
    logins = {full: name for name, full in team.items()}
    for contact in asked["data"]["contacts"]["contacts"]:
        if contact["photo"] is None and contact["name"] in logins:
            files("PUT", f"/contacts/{contact['id']}/photo", "image/jpeg", f"@{FACES}/{logins[contact['name']]}.jpg")
