# What a box says about the combined storage (demo.nix puts this after
# tell.py): the same figures as Combined storage on the Storage page.
def written(size):
    """A size the way the Storage page writes it."""
    size /= 1024**3
    return f"{size:.0f} GB" if size >= 10 else f"{size:.1f} GB"


def storage(box):
    """`GET /api/hive/storage`, asked on the box with its spare key."""
    status, said = box.execute(
        "curl -fsS --max-time 60 http://127.0.0.1:8082/api/hive/storage -H \"Authorization: Bearer "
        "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)\""
    )
    return loads(said) if status == 0 else {"on": False}


def told_by(view):
    """The figures in words, as the page shows them."""
    parts = ", ".join(
        f"{box['name']} {written(box['free'] + box['used'])}" if box["on"] else f"{box['name']} is off"
        for box in view["boxes"]
    )
    return f"{written(view['total'])} in all, {written(view['free'])} free ({parts})"


def agreed(asked, state):
    """Whether every asked box tells the same storage, in this state."""
    views = [storage(box) for box in asked]
    if not all(view["on"] and view["state"] == state for view in views):
        return None
    totals = [view["total"] for view in views]
    alike = max(totals) - min(totals) < 0.05 * max(totals)
    whole = all([box["on"] for box in view["boxes"]].count(True) == len(asked) for view in views)
    if not (alike and whole and all(view["volumes"] == views[0]["volumes"] for view in views)):
        return None
    tell("storage", view=views[0])
    return dict(zip([box.name for box in asked], views))
