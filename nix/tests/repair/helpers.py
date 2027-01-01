# What the scripts of nix/tests/repair.nix share, after deployed/box.py.
import time

SECRET = "correct-staple-battery-42"
NOTES = f"""# Mine, by hand.
x-losos:
  port: 8091
services:
  web:
    image: notes-site:latest # built last week
    environment:
      SITE_DIR: /site
      NOTES_PASSWORD: {SECRET}
      OWNER_MAIL: matus@home.example
"""
WIKI = "x-losos:\n  port: 8092\nservices:\n  web:\n    image: pages/wiki-site:latest\n"
VAULT = "x-losos:\n  port: 8093\nservices:\n  web:\n    image: ghcr.io/example/vault:1\n"
SOURCE = "/var/lib/losos/apps/{}/source/compose.yaml"


def install_app(release, title, compose):
    api("POST", "/api/apps/compose", {"release": release, "title": title, "compose": compose})


def state(name):
    rows = api("GET", "/api/services")["services"]
    return next((row["state"] for row in rows if row["name"] == name), None)


def until(what, question, minutes=30):
    for _ in range(minutes * 6):
        answer = question()
        if answer:
            return answer
        time.sleep(10)
    raise AssertionError(f"{what} did not happen; the repairs: {api('GET', '/api/repairs')}")


def ended(name, code=None):
    """The newest attempt at this service, once it is over."""
    attempts = [one for one in api("GET", "/api/repairs")["attempts"] if one["name"] == name]
    if code is not None:
        attempts = [one for one in attempts if one["code"] == code]
    return attempts[0] if attempts and attempts[0]["state"] != "running" else None


def restart(setting):
    """lososd again, with one more variable than modules/repair.nix gave it."""
    unit = "/run/systemd/system/lososd.service.d"
    box.succeed(
        f"mkdir -p {unit} && printf '[Service]\\nEnvironment={setting}\\n' > {unit}/{setting}.conf && "
        "systemctl daemon-reload && systemctl restart lososd"
    )
    box.wait_for_open_port(8082)


def kept():
    lines = internet.succeed(f"cat {KEPT} 2>/dev/null || true").splitlines()
    return [json.loads(line) for line in lines]


def asked():
    """What the models were asked."""
    return [one["asked"] for one in kept() if "asked" in one]


def pages():
    """The pages of Docker Hub and GitHub the box opened."""
    return [one["page"] for one in kept() if "page" in one]


# The switches as the pages read them; the box itself runs with them already.
SWITCHES = "  losos.ai.disable = false;\\n" + ("  losos.repair.enable = true;\\n" if AFTER else "")
box.succeed(
    "mkdir -p /etc/nixos/modules && "
    f"printf '{{ ... }}:\\n{{\\n{SWITCHES}}}\\n' > /etc/nixos/modules/overrides.nix"
)
