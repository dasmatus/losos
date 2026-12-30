import json

BASE = "https://192.168.1.1"
OWNER = ("matus", "Correct-Horse-Battery-9")
NOBODY = ("nobody", "none")
UNCLAIMED = ("unclaimed", "none")
EVA = ("eva", "Eva-Long-Password-3")
APPS = "/cloud/files /cloud/photos /cloud/notes /contacts /calendar /chat/ /repos/ /wikis /office /sheets".split()
PANES = (
    "advanced apps storage mesh market machines statistics network look hardware security account users "
    "moderation logs access credentials problems tag ai features history backup about reset"
).split()


def post(path, data, extra=""):
    """One JSON request from the laptop; fails unless the box takes it."""
    body = json.dumps(data)
    return laptop.succeed(
        f"curl -sk --fail-with-body --retry 20 --retry-all-errors --retry-delay 5 {extra} "
        f"-H 'Content-Type: application/json' -d '{body}' {BASE}{path}"
    )


def walk(person, paths):
    name, password = person
    code, said = laptop.execute(
        # The log is in the driver's shared folder, so a run can be followed from outside.
        f"set -o pipefail; mkdir -p /tmp/shots-{name}; walk-pages {BASE} {name} {password} "
        f"/tmp/shots-{name} {' '.join(paths)} 2>&1 | tee /tmp/shared/{name}.log",
        timeout=5400,
    )
    print(said)
    laptop.copy_from_machine(f"/tmp/shots-{name}")
    assert code == 0, f"the pages as {name}: the faults above"


def run(plan):
    boot(box)
    for unit in ("lososd", "nginx", "losos-cloud", "losos-repos", "losos-chat", "losos-calls", "losos-logs", "losos-office", "losos-forum"):
        box.wait_for_unit(f"{unit}.service")
    box.wait_for_open_port(8082)
    box.wait_for_open_port(443)
    box.succeed(
        "mkdir -p /etc/nixos/modules",
        """printf '{ ... }:\\n{\\n  losos.hostName = "mattbox";\\n}\\n' > /etc/nixos/modules/overrides.nix""",
        # Moved in whole: lososd commits here too, and may take the lock.
        "cp -r /etc/nixos /etc/nixos-start && cd /etc/nixos-start && git init -q -b main && git add -A && "
        "git -c user.name=box -c user.email=box@mattbox.local commit -qm Start && mv .git /etc/nixos/",
    )
    boot(laptop)
    laptop.wait_for_unit("multi-user.target")

    with subtest("a box nobody has set up refuses no page"):
        walk(UNCLAIMED, ["/"])

    with subtest("the box is claimed and has a second person"):
        spare = json.loads(post("/api/setup/claim", {"name": OWNER[0], "password": OWNER[1]}))["token"]
        person = {"name": EVA[0], "displayName": "Eva", "password": EVA[1], "groups": ["losos-account"]}
        post("/api/people", person, f"-H 'Authorization: Bearer {spare}'")
        box.wait_for_open_port(9091, timeout=1200)
        for name, password in (OWNER, EVA):
            post("/auth/api/firstfactor", {"username": name, "password": password}, "-o /dev/null")

    with subtest("nobody signed in is refused no page"):
        walk(NOBODY, ["/", "/apps", "/repos/", "/wikis"])

    with subtest("the spare key opens pages without LosOS Login's cookie"):
        walk(("spare", spare), ["/", "/apps"])

    with subtest("every page works for the owner"):
        walk(OWNER, ["/", *APPS, "/people/eva", "/apps/new", *(f"/settings/{pane}" for pane in PANES)])

    with subtest("a person's own pages work for them"):
        walk(EVA, ["/", "/people/matus", "/settings/account", "/settings/look"])

    with subtest("a page changes the box"):
        laptop.succeed(
            f"losos-capture --base {BASE} --plan {plan} --out /tmp/look "
            f"--user {OWNER[0]} --password {OWNER[1]}",
            timeout=1800,
        )
        look = box.succeed("cat /var/lib/losos/looks/*.json")
        assert "tide" in look, look
