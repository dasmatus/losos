# The handbook's pictures of the edgeless mesh, taken by the laptop on the
# LAN: the Mesh page on teambox, then what labbox's owner sees shared.
def named_like_a_box(m):
    """Save the box's name as an owner's rename does. The test only sets it in
    Nix, and the sharing switch waits for a saved name other than losos."""
    text = f'{{ ... }}:\n{{\n  losos.hostName = "{m.name}";\n}}\n'
    m.succeed(
        "mkdir -p /etc/nixos/modules",
        "if test -f /etc/nixos/modules/overrides.nix; then "
        "cp -p /etc/nixos/modules/overrides.nix /run/overrides.before; fi",
        f"printf %s {shlex.quote(text)} > /etc/nixos/modules/overrides.nix",
    )


def named_as_before(m):
    m.succeed(
        "if test -f /run/overrides.before; then "
        "mv /run/overrides.before /etc/nixos/modules/overrides.nix; "
        "else rm /etc/nixos/modules/overrides.nix; fi"
    )


def edgeless_pictures(juraj_password, eva_password):
    named_like_a_box(teambox)
    handbook_pictures(laptop, "https://teambox.local", "juraj", juraj_password, team=teambox, shots=[
        {"name": "mesh-edgeless", "path": "/mesh", "waitFor": {"selector": "main"}, "settle": 2000},
    ])
    named_as_before(teambox)
    # The second call copies into handbook/ again: set the first aside.
    first = laptop.out_dir / "handbook-teambox"
    if (laptop.out_dir / "handbook").exists():
        (laptop.out_dir / "handbook").rename(first)
    handbook_pictures(laptop, "https://labbox.local", "eva", eva_password, team=labbox, shots=[
        {"name": "edgeless-shared", "path": "/cloud/shared",
         "storage": {"losos-tour:eva": "seen"},
         "waitFor": {"text": "Booth plan.md"}, "settle": 1500},
    ])
    for png in first.glob("*/*.png"):
        (laptop.out_dir / "handbook" / png.parent.name).mkdir(parents=True, exist_ok=True)
        png.rename(laptop.out_dir / "handbook" / png.parent.name / png.name)
