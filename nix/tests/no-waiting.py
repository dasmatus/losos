# What nix/tests/no-waiting.nix checks, after home-seed.py; each @name@ is
# filled in by the Nix file.

def walk(out):
    folder = os.path.join(laptop.out_dir, out)
    os.makedirs(folder, exist_ok=True)
    run = subprocess.run(["@walk@", BASE, "socks5://127.0.0.1:1080", "matus", PASSWORD, folder],
                         capture_output=True, text=True, timeout=3600)
    print(run.stdout, run.stderr)
    assert run.returncode == 0, f"{out}: {run.stderr[-2000:]}"
    with open(os.path.join(folder, "waits.json")) as f:
        return json.load(f)

with subtest("no page of the sidebar makes a person look at a loading screen"):
    waits = walk("after")
    assert waits == [], waits
    if BEFORE:
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)
        print("before:", walk("before"))
