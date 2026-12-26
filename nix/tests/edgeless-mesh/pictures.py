# The handbook's pictures of the edgeless mesh, taken by the laptop on the
# LAN: the Mesh page on teambox, then what labbox's owner sees shared.
def edgeless_pictures(juraj_password, eva_password):
    handbook_pictures(laptop, "https://teambox.local", "juraj", juraj_password, team=teambox, shots=[
        {"name": "mesh-edgeless", "path": "/mesh", "waitFor": {"selector": "main"}, "settle": 2000},
    ])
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
