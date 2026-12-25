# The script of nix/tests/power-cut-secrets.nix.
import json

STORE = "/etc/credstore.encrypted"
UNIT = "losos-credentials.service"
API = "http://127.0.0.1:8082/api/backup/target"


def ready():
    box.wait_for_unit(UNIT)
    box.wait_for_open_port(8082)


def opened(name):
    return box.succeed(f"systemd-creds decrypt --name={name} {STORE}/{name} -")


def forget(name):
    """No sealed copy, and that much is on the disk."""
    box.succeed(f"systemctl stop {UNIT}", f"rm -f {STORE}/{name}", "sync")


def cut_power(wait):
    """Kill the machine with whatever it has not written yet, and boot it."""
    box.succeed(f"sleep {wait}")
    box.crash()
    box.start()
    ready()


def survived(name, value, wait):
    lost = box.succeed(f"find {STORE} -name '.unreadable-{name}-*'").strip()
    assert not lost, f"{name}: did not open after a cut {wait} s after the save: {lost}"
    found = box.execute(f"test -e {STORE}/{name}")[0] == 0
    assert found, f"{name}: gone after a cut {wait} s after the save"
    assert value in opened(name), f"{name}: another value after a cut {wait} s after the save"


def save_target(secret):
    token = opened("admin-token").strip()
    target = {
        "endpoint": "https://s3.example.org",
        "bucket": "boxes",
        "prefix": "mattbox",
        "region": "",
        "accessKeyId": "AKIDEXAMPLE",
        "secretAccessKey": secret,
    }
    box.succeed(
        f"curl -sSf -X POST {API} -H 'Authorization: Bearer {token}' "
        f"-H 'Content-Type: application/json' -d '{json.dumps(target)}'"
    )


failures = []


def check(what, save, name):
    for wait in (0, 10):
        with subtest(f"{what}, power cut after {wait} s"):
            forget(name)
            value = save(wait)
            cut_power(wait)
            try:
                survived(name, value, wait)
            except AssertionError as lost:
                failures.append(str(lost))
                box.succeed(f"rm -f {STORE}/.unreadable-*")


def make(_wait):
    box.succeed(f"systemctl start {UNIT}")
    return opened("made")


def adopt(wait):
    value = f"from-an-older-build-{wait}"
    box.succeed(
        "install -d -m 0700 /var/secrets",
        f"printf %s {value} > /var/secrets/adopted",
        "sync",
        f"systemctl start {UNIT}",
    )
    box.fail("test -e /var/secrets/adopted")
    return value


def save(wait):
    box.succeed(f"systemctl start {UNIT}")
    secret = f"bucket-secret-{wait}"
    save_target(secret)
    return secret


box.start()
ready()
check("a value the box made", make, "made")
check("a plaintext file adopted", adopt, "adopted")
check("the bucket's key an owner saved", save, "backup-bucket")
assert not failures, "\n".join(failures)
